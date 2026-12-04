#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::OsString;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::{collections::HashMap, sync::atomic::AtomicUsize};
use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem, Submenu, SubmenuBuilder};
use tauri::{Emitter, Manager};

mod file_io;
use file_io::{mtime_ms, read_text_file, write_text_file};

mod cli_link;

const MAX_WIKI_RESPONSE: u64 = 5 * 1024 * 1024;

fn navigation_allowed(scheme: &str, host: Option<&str>, debug: bool) -> bool {
    scheme == "tauri"
        || matches!(host, Some("tauri.localhost"))
        || (debug && matches!(host, Some("localhost" | "127.0.0.1")))
}

#[cfg(test)]
mod navigation_tests {
    use super::navigation_allowed;

    #[test]
    fn la_interfaz_no_navega_a_la_web() {
        assert!(navigation_allowed("tauri", Some("localhost"), false));
        assert!(navigation_allowed("https", Some("tauri.localhost"), false));
        assert!(!navigation_allowed("https", Some("example.org"), false));
        assert!(!navigation_allowed("file", None, false));
        assert!(navigation_allowed("http", Some("127.0.0.1"), true));
    }
}

#[derive(serde::Deserialize)]
struct ParseEnvelope {
    parse: Option<ParseResult>,
    error: Option<ApiError>,
}

#[derive(serde::Deserialize)]
struct ParseResult {
    text: String,
    #[serde(default)]
    modulestyles: Vec<String>,
    #[serde(default)]
    modules: Vec<String>,
}

#[derive(serde::Deserialize)]
struct ApiError {
    info: String,
}

#[derive(serde::Serialize)]
struct ParsedWikitext {
    html: String,
    modules: Vec<String>,
}

// Toda llamada a una wiki pasa por aquí: HTTPS sin credenciales, tiempo
// limitado, redirecciones acotadas y sin cookies (el cliente es efímero).
fn wiki_client(api_url: &str) -> Result<(reqwest::Client, reqwest::Url), String> {
    let url = reqwest::Url::parse(api_url).map_err(|_| "err.wiki.url".to_string())?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("err.wiki.not_https".into());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() < 3 && attempt.url().scheme() == "https" {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .user_agent(concat!(
            "Luca/",
            env!("CARGO_PKG_VERSION"),
            " (https://github.com/mediafranca/luca)"
        ))
        .build()
        .map_err(|e| e.to_string())?;
    Ok((client, url))
}

async fn wiki_body(response: reqwest::Response) -> Result<Vec<u8>, String> {
    if !response.status().is_success() {
        return Err(format!("err.wiki.http|{}", response.status()));
    }
    if response
        .content_length()
        .is_some_and(|n| n > MAX_WIKI_RESPONSE)
    {
        return Err("err.wiki.too_large".into());
    }
    let bytes = response.bytes().await.map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_WIKI_RESPONSE {
        return Err("err.wiki.too_large".into());
    }
    Ok(bytes.to_vec())
}

#[tauri::command]
async fn parse_wikitext(
    api_url: String,
    title: String,
    text: String,
) -> Result<ParsedWikitext, String> {
    let (client, url) = wiki_client(&api_url)?;
    let response = client
        .post(url)
        .form(&[
            ("action", "parse"),
            ("format", "json"),
            ("formatversion", "2"),
            ("prop", "text|modules"),
            ("disableeditsection", "1"),
            ("title", title.as_str()),
            ("text", text.as_str()),
        ])
        .send()
        .await
        .map_err(|e| format!("err.wiki.unreachable|{e}"))?;
    let bytes = wiki_body(response).await?;
    let envelope: ParseEnvelope =
        serde_json::from_slice(&bytes).map_err(|_| "err.wiki.invalid_json".to_string())?;
    if let Some(error) = envelope.error {
        return Err(format!("err.wiki.api|{}", error.info));
    }
    envelope
        .parse
        .map(|parsed| {
            // modulestyles son los módulos de sólo estilo; modules incluye los
            // de extensión (ext.smw.styles y compañía). load.php con
            // only=styles devuelve el CSS de ambos y omite lo que no exista.
            let mut modules = parsed.modulestyles;
            for name in parsed.modules {
                if !modules.contains(&name) {
                    modules.push(name);
                }
            }
            ParsedWikitext {
                html: parsed.text,
                modules,
            }
        })
        .ok_or_else(|| "err.wiki.no_html".into())
}

// Un nombre de módulo de ResourceLoader no lleva separadores de consulta: así
// la lista no puede inyectar parámetros en load.php.
fn valid_module_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 120
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

#[derive(serde::Deserialize)]
struct SkinsEnvelope {
    query: Option<SkinsQuery>,
}

#[derive(serde::Deserialize)]
struct SkinsQuery {
    #[serde(default)]
    skins: Vec<SkinInfo>,
}

#[derive(serde::Deserialize)]
struct SkinInfo {
    code: Option<String>,
    #[serde(default)]
    default: bool,
}

// `.wikitable`, la medida y la tipografía no están en site.styles: las trae el
// módulo de estilos de la skin por defecto de la wiki (en Casiopea,
// skins.stellanova.styles). Sin él la vista previa recibe el HTML de la wiki
// desnudo, que es justamente lo que se veía.
fn default_skin_module(body: &[u8]) -> Option<String> {
    let envelope: SkinsEnvelope = serde_json::from_slice(body).ok()?;
    let code = envelope
        .query?
        .skins
        .into_iter()
        .find(|skin| skin.default)
        .and_then(|skin| skin.code)?;
    let module = format!("skins.{code}.styles");
    valid_module_name(&module).then_some(module)
}

async fn default_skin(client: &reqwest::Client, api: &reqwest::Url) -> Option<String> {
    let mut url = api.clone();
    url.set_query(None);
    url.query_pairs_mut()
        .append_pair("action", "query")
        .append_pair("meta", "siteinfo")
        .append_pair("siprop", "skins")
        .append_pair("format", "json")
        .append_pair("formatversion", "2");
    let response = client.get(url).send().await.ok()?;
    default_skin_module(&wiki_body(response).await.ok()?)
}

// load.php vive junto a api.php: devuelve las hojas de estilo de la wiki
// (la skin, Common.css del sitio y los módulos que el parseo declaró).
#[tauri::command]
async fn fetch_wiki_styles(api_url: String, modules: Vec<String>) -> Result<String, String> {
    let (client, api) = wiki_client(&api_url)?;
    let mut names: Vec<String> = modules
        .into_iter()
        .filter(|name| valid_module_name(name))
        .collect();
    // La skin va primero: site.styles está escrito para pisarla, como en la wiki.
    if let Some(skin) = default_skin(&client, &api).await {
        if !names.contains(&skin) {
            names.insert(0, skin);
        }
    }
    if names.is_empty() {
        return Err("err.styles.no_modules".into());
    }
    let mut url = api.clone();
    {
        let mut segments = url
            .path_segments_mut()
            .map_err(|_| "err.wiki.url".to_string())?;
        segments.pop();
        segments.push("load.php");
    }
    url.set_query(None);
    url.query_pairs_mut()
        .append_pair("modules", &names.join("|"))
        .append_pair("only", "styles");
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("err.styles.unreachable|{e}"))?;
    let is_css = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("text/css"));
    if !is_css {
        return Err("err.styles.not_css".into());
    }
    let bytes = wiki_body(response).await?;
    String::from_utf8(bytes).map_err(|_| "err.styles.not_utf8".into())
}

#[cfg(test)]
mod wiki_tests {
    use super::{default_skin_module, valid_module_name};

    #[test]
    fn toma_la_skin_marcada_por_defecto() {
        let body = br#"{"query":{"skins":[
            {"code":"vector","default":false},
            {"code":"stellanova","default":true},
            {"code":"citizen"}]}}"#;
        assert_eq!(
            default_skin_module(body).as_deref(),
            Some("skins.stellanova.styles")
        );
        // Sin skin por defecto, sin código o con basura, no se pide nada.
        assert_eq!(default_skin_module(br#"{"query":{"skins":[]}}"#), None);
        assert_eq!(default_skin_module(br#"{"batchcomplete":true}"#), None);
        assert_eq!(default_skin_module(b"no-json"), None);
        assert_eq!(
            default_skin_module(br#"{"query":{"skins":[{"code":"a|b","default":true}]}}"#),
            None
        );
    }

    #[test]
    fn solo_nombres_de_modulo_inofensivos() {
        assert!(valid_module_name("site.styles"));
        assert!(valid_module_name("ext.smw.style"));
        assert!(!valid_module_name(""));
        assert!(!valid_module_name("site.styles|only=scripts"));
        assert!(!valid_module_name("a b"));
    }
}

// Analiza tanto aperturas iniciales como argumentos reenviados por la segunda
// instancia. macOS además entrega asociaciones mediante RunEvent::Opened.
// ---------- El comando `luca` en la terminal ----------
// Sólo tiene sentido donde el instalador no deja el comando: el .dmg de macOS
// y el AppImage de Linux. En Windows lo resuelve el .msi con el PATH.

#[cfg(unix)]
fn writable_dir(dir: &std::path::Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    // Los bits de permiso mienten: hay ACL, montajes de sólo lectura y dueños
    // distintos. La prueba honesta de «puedo escribir aquí» es escribir, así
    // que se crea un archivo con nuestro pid y se retira en el acto.
    let probe = dir.join(format!(".luca-write-probe-{}", std::process::id()));
    match std::fs::File::create(&probe) {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

#[cfg(unix)]
fn resolve_entry(path: &std::path::Path) -> Option<std::path::PathBuf> {
    // symlink_metadata para no seguir el enlace: queremos saber si existe la
    // entrada, y read_link para ver a dónde apunta sin resolver más allá.
    std::fs::symlink_metadata(path).ok()?;
    Some(std::fs::read_link(path).unwrap_or_else(|_| path.to_path_buf()))
}

#[cfg(unix)]
fn cli_candidates() -> Vec<std::path::PathBuf> {
    let path_var = std::env::var("PATH").unwrap_or_default();
    cli_link::candidate_dirs(&path_var, &writable_dir)
}

#[derive(serde::Serialize)]
struct CliLinkReport {
    #[serde(flatten)]
    state: cli_link::LinkState,
    candidates: Vec<String>,
}

#[tauri::command]
fn cli_link_status() -> Result<CliLinkReport, String> {
    #[cfg(unix)]
    {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let candidates = cli_candidates();
        Ok(CliLinkReport {
            state: cli_link::link_state(&exe, &candidates, &resolve_entry),
            candidates: candidates
                .iter()
                .map(|dir| dir.display().to_string())
                .collect(),
        })
    }
    #[cfg(not(unix))]
    {
        // El .msi ya añade su carpeta al PATH; no hay nada que ofrecer.
        Ok(CliLinkReport {
            state: cli_link::LinkState::NoCandidates,
            candidates: Vec::new(),
        })
    }
}

#[cfg(unix)]
#[tauri::command]
fn install_cli_link(dir: String) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = std::path::PathBuf::from(&dir);
    // Sólo una carpeta que el propio sistema ya haya ofrecido: así la petición
    // del frontend no puede escribir en cualquier sitio del disco.
    if !cli_candidates().contains(&dir) {
        return Err("err.cli.not_candidate".into());
    }
    let target = dir.join("luca");
    match cli_link::entry_state(&dir, &exe, &resolve_entry) {
        cli_link::LinkState::Linked(path) => return Ok(path),
        cli_link::LinkState::Occupied(_) => return Err("err.cli.occupied".into()),
        _ => {}
    }
    std::os::unix::fs::symlink(&exe, &target).map_err(|e| format!("err.cli.failed|{e}"))?;
    Ok(target.display().to_string())
}

// Sin argumentos a propósito: quien sabe dónde está el enlace es el mismo
// código que lo reporta, no el frontend. Y se retira únicamente si apunta a
// este ejecutable.
#[cfg(unix)]
#[tauri::command]
fn remove_cli_link() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    match cli_link::link_state(&exe, &cli_candidates(), &resolve_entry) {
        cli_link::LinkState::Linked(path) => {
            std::fs::remove_file(&path).map_err(|e| format!("err.cli.failed|{e}"))
        }
        _ => Err("err.cli.occupied".into()),
    }
}

#[cfg(not(unix))]
#[tauri::command]
fn install_cli_link(_dir: String) -> Result<String, String> {
    Err("err.cli.not_candidate".into())
}

#[cfg(not(unix))]
#[tauri::command]
fn remove_cli_link() -> Result<(), String> {
    Err("err.cli.not_candidate".into())
}

mod file_argument;

// Aperturas pendientes en frío: el sistema puede entregar varios archivos
// antes de que el frontend registre los listeners.
struct Pending {
    files: Mutex<Vec<String>>,
    new_document: AtomicBool,
}

#[derive(Default)]
struct WindowRegistry {
    next_id: AtomicUsize,
    owners: Mutex<HashMap<String, String>>,
    transfers: Mutex<HashMap<String, Vec<serde_json::Value>>>,
}

#[tauri::command]
fn create_editor_window(
    app: tauri::AppHandle,
    registry: tauri::State<WindowRegistry>,
    path: Option<String>,
    mode: Option<String>,
    fragment: Option<String>,
) -> Result<String, String> {
    let request = if let Some(path) = path {
        let mode = mode
            .filter(|value| value == "split" || value == "rendered")
            .ok_or_else(|| "Modo de vista no válido".to_string())?;
        let canonical = std::fs::canonicalize(&path).map_err(|e| e.to_string())?;
        // Reutilizar al dueño conserva cambios sin guardar y evita dos escritores.
        let owner = registry
            .owners
            .lock()
            .unwrap()
            .iter()
            .find_map(|(open_path, owner)| {
                (std::fs::canonicalize(open_path).ok().as_ref() == Some(&canonical)
                    && app.get_webview_window(owner).is_some())
                .then(|| (open_path.clone(), owner.clone()))
            });
        if let Some((path, owner)) = owner {
            registry
                .transfers
                .lock()
                .unwrap()
                .entry(owner.clone())
                .or_default()
                .push(serde_json::json!({ "openPath": path, "mode": mode, "fragment": fragment }));
            app.emit_to(&owner, "tab-transfer-available", ())
                .map_err(|e| e.to_string())?;
            focus_window(app, owner.clone())?;
            return Ok(owner);
        }
        // Comprobar lectura antes de crear la ventana, para no dejar una vacía al fallar.
        read_text_file(path.clone())?;
        Some(serde_json::json!({ "openPath": path, "mode": mode, "fragment": fragment }))
    } else {
        None
    };
    let id = registry.next_id.fetch_add(1, Ordering::SeqCst) + 1;
    let label = format!("editor-{id}");
    // El arranque recoge la petición aunque todavía no haya registrado listeners.
    if let Some(request) = request {
        registry
            .transfers
            .lock()
            .unwrap()
            .insert(label.clone(), vec![request]);
    }
    if let Err(error) =
        tauri::WebviewWindowBuilder::new(&app, &label, tauri::WebviewUrl::App("index.html".into()))
            .title("Luca")
            .inner_size(960.0, 620.0)
            // Sin esto Tauri acapara todo arrastre y las pestañas no se reordenan.
            .disable_drag_drop_handler()
            .build()
    {
        registry.transfers.lock().unwrap().remove(&label);
        return Err(error.to_string());
    }
    Ok(label)
}

#[tauri::command]
fn transfer_tab(
    app: tauri::AppHandle,
    registry: tauri::State<WindowRegistry>,
    target: String,
    payload: serde_json::Value,
) -> Result<(), String> {
    if app.get_webview_window(&target).is_none() {
        return Err("err.window.gone".into());
    }
    if let Some(path) = payload.get("path").and_then(|value| value.as_str()) {
        registry
            .owners
            .lock()
            .unwrap()
            .insert(path.to_string(), target.clone());
    }
    registry
        .transfers
        .lock()
        .unwrap()
        .entry(target.clone())
        .or_default()
        .push(payload);
    let _ = app.emit_to(&target, "tab-transfer-available", ());
    Ok(())
}

#[tauri::command]
fn take_transferred_tabs(
    registry: tauri::State<WindowRegistry>,
    window_label: String,
) -> Vec<serde_json::Value> {
    registry
        .transfers
        .lock()
        .unwrap()
        .remove(&window_label)
        .unwrap_or_default()
}

#[tauri::command]
fn claim_document(
    app: tauri::AppHandle,
    registry: tauri::State<WindowRegistry>,
    path: String,
    window_label: String,
) -> Option<String> {
    let mut owners = registry.owners.lock().unwrap();
    if let Some(owner) = owners.get(&path) {
        if owner != &window_label && app.get_webview_window(owner).is_some() {
            return Some(owner.clone());
        }
    }
    owners.insert(path, window_label);
    None
}

#[tauri::command]
fn release_document(registry: tauri::State<WindowRegistry>, path: String, window_label: String) {
    let mut owners = registry.owners.lock().unwrap();
    if owners.get(&path) == Some(&window_label) {
        owners.remove(&path);
    }
}

#[tauri::command]
fn focus_window(app: tauri::AppHandle, label: String) -> Result<(), String> {
    let window = app
        .get_webview_window(&label)
        .ok_or_else(|| "La ventana ya no existe".to_string())?;
    window
        .show()
        .and_then(|_| window.unminimize())
        .and_then(|_| window.set_focus())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn gather_windows(app: tauri::AppHandle, target: String) -> Result<(), String> {
    if app.get_webview_window(&target).is_none() {
        return Err("err.window.gone".into());
    }
    for label in app
        .webview_windows()
        .keys()
        .filter(|label| *label != &target)
    {
        let _ = app.emit_to(label, "gather-tabs", target.clone());
    }
    focus_window(app, target)
}

// Cerrar la última pestaña vacía la ventana. «main» sólo se oculta: recibe
// las aperturas del sistema y el menú. Fuera de macOS, sin otra ventana
// visible, la app termina.
#[tauri::command]
fn close_emptied_window(app: tauri::AppHandle, window: tauri::WebviewWindow) -> Result<(), String> {
    if !cfg!(target_os = "macos") && !any_other_visible(&app, window.label()) {
        app.exit(0);
        return Ok(());
    }
    // destroy y no close: close volvería a pasar por CloseRequested.
    if window.label() == "main" {
        window.hide()
    } else {
        window.destroy()
    }
    .map_err(|e| e.to_string())
}

fn any_other_visible(app: &tauri::AppHandle, label: &str) -> bool {
    app.webview_windows()
        .values()
        .any(|w| w.label() != label && w.is_visible().unwrap_or(false))
}

#[tauri::command]
fn window_at_point(app: tauri::AppHandle, x: f64, y: f64, exclude: String) -> Option<String> {
    for (label, window) in app.webview_windows() {
        if label == exclude || !window.is_visible().unwrap_or(false) {
            continue;
        }
        let scale = window.scale_factor().ok()?;
        let position = window.outer_position().ok()?;
        let size = window.outer_size().ok()?;
        let left = position.x as f64 / scale;
        let top = position.y as f64 / scale;
        let right = left + size.width as f64 / scale;
        let bottom = top + size.height as f64 / scale;
        if x >= left && x <= right && y >= top && y <= bottom {
            return Some(label);
        }
    }
    None
}

// I/O byte-fiel: el archivo se guarda tal cual lo escribió el usuario.
#[tauri::command]
fn read_file(path: String) -> Result<String, String> {
    read_text_file(path)
}

// Guardado atómico: escribe a un temporal y lo renombra sobre el destino
// (rename es atómico en el mismo volumen). Devuelve el mtime resultante en ms.
#[tauri::command]
fn write_file(path: String, contents: String) -> Result<u64, String> {
    write_text_file(path, contents)
}

// mtime en ms desde epoch, para detectar cambios externos antes de sobrescribir.
#[tauri::command]
fn stat(path: String) -> Option<u64> {
    mtime_ms(&path).ok()
}

#[tauri::command]
fn allow_preview_asset(app: tauri::AppHandle, path: String) -> Result<String, String> {
    const MEDIA_EXTENSIONS: &[&str] = &[
        "apng", "avif", "bmp", "gif", "jpeg", "jpg", "png", "svg", "webp", "aac", "flac", "m4a",
        "mp3", "oga", "ogg", "wav", "m4v", "mov", "mp4", "ogv", "webm",
    ];
    let canonical = std::fs::canonicalize(path).map_err(|e| e.to_string())?;
    let extension = canonical
        .extension()
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| "err.asset.no_extension".to_string())?;
    if !MEDIA_EXTENSIONS.contains(&extension.as_str()) {
        return Err("err.asset.not_media".into());
    }
    app.asset_protocol_scope()
        .allow_file(&canonical)
        .map_err(|e| e.to_string())?;
    Ok(canonical.to_string_lossy().into_owned())
}

#[tauri::command]
fn take_opened_files(state: tauri::State<Pending>) -> Vec<String> {
    std::mem::take(&mut *state.files.lock().unwrap())
}

#[tauri::command]
fn take_new_document(state: tauri::State<Pending>) -> bool {
    state.new_document.swap(false, Ordering::SeqCst)
}

// Exportar a PDF. En macOS Tauri sustituye `window.print()` por una impresión
// nativa cuyo NSPrintInfo lleva márgenes cero, y WebKit pagina con el área
// imprimible del sistema (ignora `@page`): el texto llegaba al borde de la hoja.
// Aquí se imprime igual que wry, pero con márgenes reales. En otras plataformas
// devuelve error y el frontend usa `window.print()`.
#[tauri::command]
fn print_with_margins(webview: tauri::Webview, filename: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        webview
            .with_webview(move |w| unsafe {
                use objc2::runtime::{AnyObject, Sel};
                use objc2::{class, msg_send};
                let wk = w.inner() as *mut AnyObject;
                let info: *mut AnyObject = msg_send![class!(NSPrintInfo), sharedPrintInfo];
                // 20 mm arriba/abajo y 18 mm a los lados, en puntos (1 mm = 72/25.4 pt).
                let (v, h): (f64, f64) = (20.0 * 72.0 / 25.4, 18.0 * 72.0 / 25.4);
                let _: () = msg_send![info, setTopMargin: v];
                let _: () = msg_send![info, setBottomMargin: v];
                let _: () = msg_send![info, setLeftMargin: h];
                let _: () = msg_send![info, setRightMargin: h];
                let op: *mut AnyObject = msg_send![wk, printOperationWithPrintInfo: info];
                let title: *mut AnyObject = msg_send![class!(NSString), alloc];
                let title: *mut AnyObject = msg_send![title, initWithBytes: filename.as_ptr(), length: filename.len(), encoding: 4usize];
                let _: () = msg_send![op, setJobTitle: title];
                let _: () = msg_send![title, release];
                let _: () = msg_send![op, setCanSpawnSeparateThread: true];
                let window: *mut AnyObject = msg_send![wk, window];
                let _: () = msg_send![op, runOperationModalForWindow: window, delegate: std::ptr::null_mut::<AnyObject>(), didRunSelector: None::<Sel>, contextInfo: std::ptr::null_mut::<std::ffi::c_void>()];
            })
            .map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (webview, filename);
        Err("err.print.unsupported".into())
    }
}

// Submenú «Archivo ▸ Abrir reciente». El frontend guarda la lista de recientes
// y la vuelca aquí con `set_recent_files`; los ítems emiten `recent:<índice>`.
struct RecentMenu(Mutex<Option<Submenu<tauri::Wry>>>);

// Las etiquetas del menú, tal como las envió el frontend. Se guardan para que
// set_recent_files pueda rotular su submenú sin volver a pedirlas.
type MenuLabelMap = std::collections::HashMap<String, String>;
struct MenuLabels(Mutex<MenuLabelMap>);

#[tauri::command]
fn set_menu_labels(app: tauri::AppHandle, labels: MenuLabelMap) -> Result<(), String> {
    *app.state::<MenuLabels>().0.lock().unwrap() = labels;
    let stored = app.state::<MenuLabels>().0.lock().unwrap().clone();
    build_menu(&app, &stored).map_err(|e| e.to_string())
}

fn recent_label(path: &str) -> String {
    let p = std::path::Path::new(path);
    let name = p
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string());
    match p
        .parent()
        .and_then(|d| d.file_name())
        .map(|d| d.to_string_lossy().to_string())
    {
        Some(dir) if !dir.is_empty() => format!("{name}  —  {dir}"),
        _ => name,
    }
}

#[tauri::command]
fn set_recent_files(
    app: tauri::AppHandle,
    menu: tauri::State<RecentMenu>,
    labels: tauri::State<MenuLabels>,
    paths: Vec<String>,
) -> Result<(), String> {
    let lbl = |key: &str, fallback: &str| -> String {
        labels
            .0
            .lock()
            .unwrap()
            .get(key)
            .map(String::as_str)
            .filter(|value| !value.is_empty())
            .unwrap_or(fallback)
            .to_string()
    };
    let guard = menu.0.lock().unwrap();
    let Some(submenu) = guard.as_ref() else {
        return Ok(());
    };
    let err = |e: tauri::Error| e.to_string();
    for entry in submenu.items().map_err(err)? {
        submenu.remove(&entry).map_err(err)?;
    }
    if paths.is_empty() {
        let none =
            MenuItemBuilder::with_id("recent_none", lbl("file.recent_none", "Sin recientes"))
                .enabled(false)
                .build(&app)
                .map_err(err)?;
        return submenu.append(&none).map_err(err);
    }
    for (index, path) in paths.iter().enumerate().take(20) {
        let item = MenuItemBuilder::with_id(format!("recent:{index}"), recent_label(path))
            .build(&app)
            .map_err(err)?;
        submenu.append(&item).map_err(err)?;
    }
    submenu
        .append(&PredefinedMenuItem::separator(&app).map_err(err)?)
        .map_err(err)?;
    let clear =
        MenuItemBuilder::with_id("recent_clear", lbl("file.recent_clear", "Vaciar recientes"))
            .build(&app)
            .map_err(err)?;
    submenu.append(&clear).map_err(err)
}

#[cfg(test)]
mod recent_tests {
    use super::recent_label;

    #[test]
    fn etiqueta_con_nombre_y_carpeta() {
        assert_eq!(recent_label("/home/h/textos/nota.md"), "nota.md  —  textos");
        assert_eq!(recent_label("nota.md"), "nota.md");
    }
}

// Tras instalar una actualización. El frontend sólo lo llama sin cambios sin
// guardar y con la sesión ya escrita.
#[tauri::command]
fn restart_app(app: tauri::AppHandle) {
    app.restart();
}

// Menú nativo. Los ítems propios emiten su id al frontend (evento "menu"); los
// predefinidos (deshacer/copiar/pegar, salir…) los maneja el sistema.
// El menú nativo no tiene catálogo propio: el frontend le envía las etiquetas
// traducidas (ui/i18n.js es la única fuente de texto de la app). Los literales
// españoles que quedan aquí son sólo el arranque, para los milisegundos
// anteriores a que la ventana cargue y llame a set_menu_labels.
fn build_menu(app: &tauri::AppHandle, labels: &MenuLabelMap) -> tauri::Result<()> {
    let lbl = |key: &str, fallback: &'static str| -> String {
        labels
            .get(key)
            .map(String::as_str)
            .filter(|value| !value.is_empty())
            .unwrap_or(fallback)
            .to_string()
    };
    let item = |id: &str, label: &str, accel: Option<&str>| {
        let mut b = MenuItemBuilder::with_id(id, label);
        if let Some(a) = accel {
            b = b.accelerator(a);
        }
        b.build(app)
    };

    let prefs_mermaid = item(
        "prefs_mermaid",
        &lbl("app.prefs", "Preferencias…"),
        Some("CmdOrCtrl+,"),
    )?;
    let about = item("about", &lbl("app.about", "Acerca de Luca"), None)?;
    let check_updates = item(
        "check_updates",
        &lbl("app.check_updates", "Buscar actualizaciones…"),
        None,
    )?;
    let install_cli = item(
        "install_cli",
        &lbl("app.install_cli", "Agregar luca a la línea de comandos…"),
        None,
    )?;

    let app_menu = SubmenuBuilder::new(app, "Luca")
        .item(&about)
        .item(&check_updates)
        .item(&install_cli)
        .separator()
        .item(&prefs_mermaid)
        .separator()
        .services()
        .separator()
        .hide()
        .hide_others()
        .show_all()
        .separator()
        .quit()
        .build()?;

    let recientes = SubmenuBuilder::new(app, lbl("file.recent", "Abrir reciente"))
        .item(
            &MenuItemBuilder::with_id("recent_none", lbl("file.recent_none", "Sin recientes"))
                .enabled(false)
                .build(app)?,
        )
        .build()?;
    *app.state::<RecentMenu>().0.lock().unwrap() = Some(recientes.clone());

    let archivo = SubmenuBuilder::new(app, lbl("file", "Archivo"))
        .item(&item(
            "new",
            &lbl("file.new", "Nuevo"),
            Some("CmdOrCtrl+N"),
        )?)
        .item(&item(
            "open",
            &lbl("file.open", "Abrir…"),
            Some("CmdOrCtrl+O"),
        )?)
        .item(&recientes)
        .separator()
        .item(&item(
            "save",
            &lbl("file.save", "Guardar"),
            Some("CmdOrCtrl+S"),
        )?)
        .item(&item(
            "save_as",
            &lbl("file.save_as", "Guardar como…"),
            Some("CmdOrCtrl+Shift+S"),
        )?)
        .separator()
        .item(&item(
            "export_pdf",
            &lbl("file.export_pdf", "Exportar (PDF)…"),
            Some("CmdOrCtrl+E"),
        )?)
        .separator()
        .item(&prefs_mermaid)
        .separator()
        .item(&item(
            "close_tab",
            &lbl("file.close_tab", "Cerrar pestaña"),
            Some("CmdOrCtrl+W"),
        )?)
        .build()?;

    let edicion = SubmenuBuilder::new(app, lbl("edit", "Edición"))
        .undo()
        .redo()
        .separator()
        .item(&item(
            "select_next_occurrence",
            &lbl("edit.select_next", "Seleccionar siguiente aparición"),
            Some("CmdOrCtrl+D"),
        )?)
        .item(&item(
            "footnote",
            &lbl("edit.footnote", "Insertar nota al pie"),
            Some("CmdOrCtrl+Alt+F"),
        )?)
        .separator()
        .cut()
        .copy()
        .paste()
        .select_all()
        .build()?;

    let vista = SubmenuBuilder::new(app, lbl("view", "Vista"))
        .item(&item(
            "mode_source",
            &lbl("view.source", "Código fuente"),
            Some("CmdOrCtrl+1"),
        )?)
        .item(&item(
            "mode_split",
            &lbl("view.split", "Vista dividida"),
            Some("CmdOrCtrl+2"),
        )?)
        .item(&item(
            "mode_rendered",
            &lbl("view.rendered", "Texto renderizado"),
            Some("CmdOrCtrl+3"),
        )?)
        .separator()
        .item(&item(
            "outline",
            &lbl("view.outline", "Esquema de encabezados"),
            None,
        )?)
        .separator()
        .item(&item(
            "zen",
            &lbl("view.zen", "Modo zen"),
            Some("CmdOrCtrl+Shift+Z"),
        )?)
        .build()?;

    let ventana = SubmenuBuilder::new(app, lbl("window", "Ventana"))
        .item(&item(
            "new_window",
            &lbl("window.new", "Nueva ventana"),
            Some("CmdOrCtrl+Shift+N"),
        )?)
        .item(&item(
            "detach_tab",
            &lbl("window.detach", "Mover pestaña a nueva ventana"),
            Some("CmdOrCtrl+Shift+M"),
        )?)
        .item(&item(
            "move_tab_left",
            &lbl("window.tab_left", "Mover pestaña a la izquierda"),
            Some("Alt+Shift+Left"),
        )?)
        .item(&item(
            "move_tab_right",
            &lbl("window.tab_right", "Mover pestaña a la derecha"),
            Some("Alt+Shift+Right"),
        )?)
        .separator()
        .item(&item(
            "gather_windows",
            &lbl("window.gather", "Reunir todas las ventanas"),
            None,
        )?)
        .separator()
        .minimize()
        .build()?;

    let ayuda = SubmenuBuilder::new(app, lbl("help", "Ayuda"))
        .item(&item(
            "command_palette",
            &lbl("help.palette", "Paleta de comandos…"),
            Some("CmdOrCtrl+Shift+P"),
        )?)
        .item(&item(
            "shortcuts",
            &lbl("help.shortcuts", "Atajos de teclado"),
            Some("F1"),
        )?)
        .build()?;

    let menu = MenuBuilder::new(app)
        .items(&[&app_menu, &archivo, &edicion, &vista, &ventana, &ayuda])
        .build()?;
    app.set_menu(menu)?;
    Ok(())
}

fn main() {
    let startup_args: Vec<OsString> = std::env::args_os().collect();
    match file_argument::requested_information(startup_args.clone()) {
        Some("help") => {
            println!(
                "Luca {}\n\nUso: luca [--new] [--] [archivo …]\n\n  Admite .md, .markdown, .wiki, .wikitext, .mw y .txt.\n\n  --new          crea una pestaña vacía\n  -h, --help     muestra esta ayuda\n  -V, --version  muestra la versión",
                env!("CARGO_PKG_VERSION")
            );
            return;
        }
        Some("version") => {
            println!("Luca {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        _ => {}
    }
    let startup_cwd = std::env::current_dir().unwrap_or_default();
    let startup_request = file_argument::parse_launch_arguments(startup_args, &startup_cwd);

    tauri::Builder::default()
        .plugin(
            tauri::plugin::Builder::<_, ()>::new("navigation-guard")
                .on_navigation(|_, url| {
                    navigation_allowed(url.scheme(), url.host_str(), cfg!(debug_assertions))
                })
                .build(),
        )
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            let request = file_argument::parse_launch_arguments(args, std::path::Path::new(&cwd));
            if let Some(pending) = app.try_state::<Pending>() {
                pending.files.lock().unwrap().extend(request.files);
                if request.new_document {
                    pending.new_document.store(true, Ordering::SeqCst);
                }
            }
            let _ = app.emit("launch-request", ());
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .manage(Pending {
            files: Mutex::new(Vec::new()),
            new_document: AtomicBool::new(false),
        })
        .manage(WindowRegistry::default())
        .invoke_handler(tauri::generate_handler![
            restart_app,
            read_file,
            write_file,
            stat,
            allow_preview_asset,
            take_opened_files,
            set_recent_files,
            set_menu_labels,
            cli_link_status,
            install_cli_link,
            remove_cli_link,
            take_new_document,
            print_with_margins,
            close_emptied_window,
            parse_wikitext,
            fetch_wiki_styles,
            create_editor_window,
            transfer_tab,
            take_transferred_tabs,
            claim_document,
            release_document,
            focus_window,
            gather_windows,
            window_at_point
        ])
        .setup(move |app| {
            // macOS entrega el doble clic del Finder (RunEvent::Opened) antes de
            // Ready: añadir, no sustituir, o ese archivo se pierde.
            app.state::<Pending>()
                .files
                .lock()
                .unwrap()
                .extend(startup_request.files.clone());
            if startup_request.new_document {
                app.state::<Pending>()
                    .new_document
                    .store(true, Ordering::SeqCst);
            }
            app.manage(RecentMenu(Mutex::new(None)));
            app.manage(MenuLabels(Mutex::new(MenuLabelMap::new())));
            build_menu(app.handle(), &MenuLabelMap::new())?;
            Ok(())
        })
        // Con «main» oculta, cerrar a mano la última ventana visible no debe
        // dejar la app viva e invisible fuera de macOS.
        .on_window_event(|window, event| {
            // El botón de cierre no destruye la ventana: el frontend cierra sus
            // pestañas, confirmando las que tienen cambios, y la vacía decide
            // (close_emptied_window) si se oculta, se destruye o termina la app.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.emit_to(window.label(), "menu", "close_window");
                return;
            }
            if !cfg!(target_os = "macos")
                && matches!(event, tauri::WindowEvent::Destroyed)
                && !any_other_visible(window.app_handle(), window.label())
            {
                window.app_handle().exit(0);
            }
        })
        .on_menu_event(|app, event| {
            let focused = app
                .webview_windows()
                .into_values()
                .find(|window| window.is_focused().unwrap_or(false))
                .or_else(|| app.get_webview_window("main"));
            if let Some(w) = focused {
                let _ = w.emit_to(w.label(), "menu", event.id().0.clone());
            }
        })
        .build(tauri::generate_context!())
        .expect("error while running luca")
        .run(move |app, event| {
            // macOS entrega los archivos de "Abrir con…" como RunEvent::Opened.
            #[cfg(target_os = "macos")]
            {
                // Clic en el Dock sin ventanas visibles: vuelve «main».
                if let tauri::RunEvent::Reopen {
                    has_visible_windows: false,
                    ..
                } = event
                {
                    if let Some(w) = app.get_webview_window("main") {
                        let _ = w.show();
                        let _ = w.set_focus();
                    }
                    return;
                }
                if let tauri::RunEvent::Opened { urls } = event {
                    let paths = urls
                        .iter()
                        .filter_map(|u| u.to_file_path().ok())
                        .map(|p| p.to_string_lossy().into_owned())
                        .collect::<Vec<_>>();
                    if !paths.is_empty() {
                        app.state::<Pending>()
                            .files
                            .lock()
                            .unwrap()
                            .extend(paths.clone());
                        let _ = app.emit("launch-request", ());
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                        }
                    }
                }
            }
            #[cfg(not(target_os = "macos"))]
            {
                let _ = (app, event);
            }
        });
}
