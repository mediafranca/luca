import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";

import { externalWebUrl, isEditablePreviewMode, isInternalAnchor, localFileLink, scopeWikiCss } from "../ui/preview-behavior.js";

test("resuelve archivos enlazados respecto al documento, con espacios y anclajes", () => {
  for (const [href, base, path, fragment = ""] of [
    ["../capítulos/otra%20página.md#secci%C3%B3n", "/libro/textos/inicio.md", "/libro/capítulos/otra página.md", "sección"],
    ["./capitulo.wiki", "C:\\libro\\inicio.md", "C:/libro/capitulo.wiki"],
    ["C:\\libro\\otro.mw", null, "C:/libro/otro.mw"],
    ["file:///tmp/nota%23uno.txt", null, "/tmp/nota#uno.txt"],
    ["/tmp/notas.markdown", null, "/tmp/notas.markdown"],
  ]) assert.deepEqual(localFileLink(href, base), { path, fragment });
});

test("no trata enlaces web, esquemas ajenos, imágenes ni rutas sin base como documentos", () => {
  for (const href of ["https://example.org/a.md", "//example.org/a.md", "javascript:alert(1)", "data:text/plain,a.md", "mailto:a@b.md", "file://servidor/a.md", "#nota", "imagen.png", "mal%XX.md"]) {
    assert.equal(localFileLink(href, "/libro/inicio.md"), null, href);
  }
  assert.equal(localFileLink("capitulo.md", null), null);
});

test("pulsar un enlace local pide otra ventana con el modo de origen y no edita el bloque", async () => {
  const app = readFileSync(new URL("../ui/app.js", import.meta.url), "utf8").replace(/\r\n/g, "\n");
  const start = app.indexOf('previewsEl.addEventListener("click"');
  const source = app.slice(start, app.indexOf("\nasync function toggleZen", start));
  for (const mode of ["split", "rendered"]) {
    let handler, invocation, prevented = false;
    runInNewContext(source, {
      previewsEl: { addEventListener: (_, fn) => { handler = fn; } },
      active: { path: "/libro/inicio.md" },
      document: { body: { dataset: { mode } } },
      window: { location: { href: "tauri://localhost/" } },
      externalWebUrl, isInternalAnchor, localFileLink,
      TAURI: { core: { invoke: async (command, options) => { invocation = { command, ...options }; } } },
      alert: (error) => { throw error; },
    });
    await handler({
      target: { closest: () => ({ getAttribute: () => "capitulo.md#titulo" }) },
      preventDefault() { prevented = true; }, stopPropagation() {},
    });
    assert.equal(prevented, true);
    assert.deepEqual(JSON.parse(JSON.stringify(invocation)), {
      command: "create_editor_window", path: "/libro/capitulo.md", mode, fragment: "titulo",
    });
  }
});

test("la ventana receptora abre el archivo, aplica el modo heredado y muestra el anclaje", async () => {
  const app = readFileSync(new URL("../ui/app.js", import.meta.url), "utf8").replace(/\r\n/g, "\n");
  const start = app.indexOf("async function receiveTransferredTabs()");
  const source = app.slice(start, app.indexOf("\n}\n", start) + 3);
  for (const mode of ["split", "rendered"]) {
    const calls = [];
    const doc = { previewEl: { querySelector: () => ({ scrollIntoView() { calls.push("anchor"); } }) } };
    await runInNewContext(`${source}\nreceiveTransferredTabs()`, {
      TAURI: { core: { invoke: async () => [{ openPath: "/libro/capitulo.md", mode, fragment: "titulo" }] } },
      windowLabel: "editor-1", docs: [], CSS: { escape: (id) => id },
      openPath: async (path) => { calls.push(path); return doc; },
      applyMode: async (value) => { calls.push(value); await Promise.resolve(); calls.push("render"); },
      alert: (error) => { throw error; },
    });
    assert.deepEqual(calls, ["/libro/capitulo.md", mode, "render", "anchor"]);
  }
});

test("envía enlaces web absolutos al navegador del sistema", () => {
  assert.equal(externalWebUrl("https://mediafranca.net/luca"), "https://mediafranca.net/luca");
  assert.equal(externalWebUrl("http://example.org"), "http://example.org/");
  assert.equal(externalWebUrl("//example.org/a", "https://luca.invalid/"), "https://example.org/a");
});

test("deja anclajes y rutas locales dentro de Luca", () => {
  assert.equal(externalWebUrl("#instalacion"), null);
  assert.equal(isInternalAnchor("#instalacion"), true);
  assert.equal(isInternalAnchor(" https://example.org"), false);
  assert.equal(externalWebUrl("capitulo.md"), null);
  assert.equal(externalWebUrl("./imagen.png"), null);
  assert.equal(externalWebUrl("mailto:hola@example.org"), null);
});

test("la edición renderizada está disponible en vista mixta y completa", () => {
  assert.equal(isEditablePreviewMode("source"), false);
  assert.equal(isEditablePreviewMode("split"), true);
  assert.equal(isEditablePreviewMode("rendered"), true);
});

test("la hoja de la wiki se reancla al shadow root sin tocar sus clases", () => {
  // Los tokens de la wiki viven en :root; dentro del shadow root hay que
  // colgarlos de :host o no pinta nada.
  assert.equal(scopeWikiCss(":root{--sn-papel-50:#fcfbf7}"), ":host{--sn-papel-50:#fcfbf7}");
  assert.equal(scopeWikiCss("html,body{margin:0}"), ":host,.wiki-body{margin:0}");
  assert.equal(scopeWikiCss("body .mw-parser-output{color:red}"), ".wiki-body .mw-parser-output{color:red}");
  assert.equal(scopeWikiCss("@media print{:root{--x:1}}"), "@media print{:host{--x:1}}");

  // Clases y ids que sólo contienen la palabra no se reescriben.
  for (const intacto of [".mw-body{a:1}", "#bodyContent{a:1}", ".mw-body-content{a:1}", "[class*=body]{a:1}"]) {
    assert.equal(scopeWikiCss(intacto), intacto);
  }
  // Las rutas de url() quedan como están.
  assert.equal(scopeWikiCss("a{background:url(/w/body.png)}"), "a{background:url(/w/body.png)}");
});

// Un @font-face dentro de un shadow root no se registra: la familia la resuelve
// el @font-face del documento, y Luca empaqueta las que pide la wiki.
test("los @font-face de la wiki se descartan y la familia se conserva", () => {
  const css = "@font-face{font-family:'IBM Plex Sans';src:url(/skins/x.woff2) format('woff2')}"
    + ":root{--sn-font-sans:'IBM Plex Sans',system-ui,sans-serif}"
    + "body{font-family:var(--sn-font-sans)}";
  const out = scopeWikiCss(css);
  assert.doesNotMatch(out, /@font-face/);
  // Lo que importa sobrevive: la variable y quien la usa.
  assert.match(out, /:host\{--sn-font-sans:'IBM Plex Sans',system-ui,sans-serif\}/);
  assert.match(out, /\.wiki-body\{font-family:var\(--sn-font-sans\)\}/);
});

// data-wiki-styles suelta el padding del panel para que la medida la ponga la
// wiki. Si la bandera sobrevive a un cambio de formato, el Markdown se queda
// sin márgenes y el texto llega al borde.
test("la bandera de estilos de wiki se limpia antes de ramificar por formato", () => {
  const app = readFileSync(new URL("../ui/app.js", import.meta.url), "utf8").replace(/\r\n/g, "\n");
  const pone = [...app.matchAll(/setAttribute\("data-wiki-styles"/g)];
  const quita = [...app.matchAll(/removeAttribute\("data-wiki-styles"\)/g)];
  assert.equal(pone.length, 1, "sólo showWikiHtml debe poner la bandera");
  assert.equal(quita.length, 1, "una sola limpieza, no una por rama");

  const render = app.indexOf("async function renderDoc");
  const rama = app.indexOf('if (doc.format === "wikitext")', render);
  assert.ok(render !== -1 && rama !== -1);
  assert.ok(
    quita[0].index > render && quita[0].index < rama,
    "la limpieza vive en renderDoc, antes del if de formato",
  );
});

test("interpola el scroll entre bloques en ambos sentidos", async () => {
  const { lineToY, yToLine } = await import("../ui/preview-behavior.js");
  const anchors = [{ line: 1, y: 0 }, { line: 5, y: 100 }, { line: 6, y: 400 }, { line: 11, y: 500 }];
  assert.equal(lineToY(anchors, 3), 50);
  assert.equal(lineToY(anchors, 5.5), 250);
  assert.equal(lineToY(anchors, 0), 0);
  assert.equal(lineToY(anchors, 99), 500);
  assert.equal(yToLine(anchors, 250), 5.5);
  assert.equal(yToLine(anchors, lineToY(anchors, 8.2)), 8.2);
  assert.equal(lineToY([], 3), 0);
});
