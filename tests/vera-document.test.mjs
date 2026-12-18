import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import { transformSync } from "esbuild";
import { EditorState } from "@codemirror/state";
import { readVeraManifest, parseVeraPage, applyVeraChanges } from "../ui/vera-document.js";
import { veraKeyBindings } from "../ui/vera-editor-keys.js";
import { interpretedFormat } from "../ui/document-format.js";
import { transferableTab } from "../ui/window-transfer.js";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8").replace(/\r\n/g, "\n");
const oracle = transformSync(read("./fixtures/vera/external-editing-166b150c.ts"), { loader: "ts", format: "esm" }).code;
const { planExternalPageEdits } = await import(`data:text/javascript;base64,${Buffer.from(oracle).toString("base64")}`);

// Fixture from VERA packages/web/test/external-editing.test.ts at PR #295.
const blocks = [
  { stableId: "block:raiz", content: "Raíz", parent: null, position: 0 },
  { stableId: "block:hijo", content: "Hijo\ncon segunda línea", parent: "block:raiz", position: 0 },
  { stableId: "block:otro", content: "Otro", parent: null, position: 1 },
];
const base = ["tipo:: nota", "", "- Raíz", "  color:: azul", "\t- Hijo", "\t  con segunda línea", "- Otro", ""].join("\n");
const manifestSource = JSON.stringify({
  version: 1, sessionId: "session:prueba", target: { graph: "graph:vera", kind: "page_markdown", page: "page:prueba" },
  baseSequence: 7, stableBlockIds: blocks.map((block) => block.stableId), status: "active", future: { unknown: true },
});
const manifest = readVeraManifest(manifestSource);

test("sólo reconoce un manifiesto VERA versión 1 de página Markdown", () => {
  assert.deepEqual(manifest.stableBlockIds, blocks.map((block) => block.stableId));
  for (const text of ["", "{mal", "null", '{"version":2,"target":{"kind":"page_markdown"}}', '{"version":1,"target":{"kind":"block_markdown"}}']) {
    assert.equal(readVeraManifest(text), null);
  }
});

const app = read("../ui/app.js").replace(/\r\n/g, "\n");
const functionSource = (name) => {
  const start = app.indexOf(`async function ${name}(`);
  return app.slice(start, app.indexOf("\n}\n", start) + 3);
};

test("la detección lee el manifiesto hermano para .md, .txt, .vera o sin extensión", async () => {
  for (const path of ["/sesion/pagina.md", "/sesion/pagina.txt", "/sesion/pagina.vera", "/sesion/borrador"]) {
    let asked;
    const found = await runInNewContext(`${functionSource("loadVeraManifest")}\nloadVeraManifest(path)`, {
      path, baseName: (p) => p.split("/").at(-1), getDocDir: () => "/sesion", readVeraManifest,
      TAURI: { core: { invoke: async (command, input) => { asked = [command, input.path]; return manifestSource; } } },
    });
    assert.deepEqual(asked, ["read_file", "/sesion/manifest.json"]);
    assert.deepEqual(found, manifest);
  }
  const missing = await runInNewContext(`${functionSource("loadVeraManifest")}\nloadVeraManifest('/libre/a.vera')`, {
    baseName: () => "a.vera", getDocDir: () => "/libre", readVeraManifest,
    TAURI: { core: { invoke: async () => { throw new Error("not found"); } } },
  });
  assert.equal(missing, null, ".vera no basta para asumir una sesión");
});

const save = async (source, copy = false) => {
  const writes = [];
  const eol = source.includes("\r\n") ? "\r\n" : "\n";
  const state = EditorState.create({ doc: source, extensions: [EditorState.lineSeparator.of(eol)] });
  const doc = {
    path: "/sesion/pagina.md", lastMtime: 10, dirty: true,
    format: "vera", formatSelection: "auto", veraManifest: structuredClone(manifest),
    ed: { getSource: () => state.sliceDoc(), setFormat() {} },
  };
  await runInNewContext(`${functionSource("saveDoc")}\nsaveDoc(doc, copy)`, {
    doc, copy, active: null, windowLabel: "main", interpretedFormat, t: (key) => key,
    rememberFormatSelection() {}, rememberRecent() {}, renderTabs() {}, updateFormatControls() {}, renderDoc() {}, saveSessionSoon() {},
    TAURI: {
      dialog: { save: async () => "/copia/pagina.vera" },
      core: { invoke: async (command, input) => {
        assert.ok(["stat", "write_file", "claim_document", "release_document"].includes(command), "guardar no invoca el grafo");
        if (command === "write_file") { writes.push(input); return 11; }
        return command === "stat" ? 10 : null;
      } },
    },
  });
  assert.equal(writes.length, 1);
  assert.notEqual(writes[0].path, "/sesion/manifest.json");
  return { doc, saved: writes[0].contents };
};

test("guardar el fixture conserva bytes, árbol, propiedades y correspondencia posicional con stableBlockIds", async () => {
  for (const source of [base, base.replace(/\n/g, "\r\n"), `${base}  {{macro-desconocida}}\n  futuro:: valor desconocido\n`]) {
    const parsed = parseVeraPage(source);
    assert.equal(parsed.lines.map((line) => line.raw).join(""), source);
    assert.equal(parsed.blocks.map((block) => source.slice(block.from, block.to)).join(""), source.slice(parsed.blocks[0].from));
    assert.deepEqual(parsed.blocks.map((block) => block.depth), [0, 1, 0]);
    const { doc, saved } = await save(source);
    assert.equal(saved, source);
    assert.deepEqual(doc.veraManifest, manifest);
    assert.equal(JSON.stringify(doc.veraManifest), manifestSource);
    assert.equal(doc.format, "vera");
  }
});

test("VERA acepta el texto editado por Luca con las identidades originales", async () => {
  const external = base.replace("- Raíz", "- Raíz corregida").replace("\t  con segunda línea", "\t  ampliado");
  const { saved } = await save(external);
  assert.deepEqual(planExternalPageEdits(base, saved, blocks), {
    kind: "ready", edits: [
      { kind: "edit_block", block: "block:raiz", content: "Raíz corregida" },
      { kind: "edit_block", block: "block:hijo", content: "Hijo\nampliado" },
    ],
  });
});

test("VERA #295 crea raíces e hijos nuevos después del round-trip sin que Luca invente IDs", async () => {
  for (const external of [
    base.replace("- Otro", "- Nuevo desde Luca\n- Otro"),
    base.replace("- Otro", "- Sección nueva\n\t- Descendiente nuevo\n- Otro"),
    base.replace("\t  con segunda línea", "\t  con segunda línea\n\t- Segundo hijo"),
  ]) {
    const { doc, saved } = await save(external);
    let next = 0;
    const result = planExternalPageEdits(base, saved, blocks, "page:prueba", () => `block:nuevo-${++next}`);
    assert.equal(result.kind, "ready");
    assert.ok(result.edits.every((edit) => edit.kind === "create_block"));
    assert.equal(result.edits.length, parseVeraPage(external).blocks.length - blocks.length);
    assert.deepEqual(doc.veraManifest.stableBlockIds, manifest.stableBlockIds);
  }
});

test("guardar no oculta divergencias de propiedades, borrado o jerarquía ante VERA", async () => {
  for (const source of [base.replace("color:: azul", "color:: rojo"), base.replace("\t- Hijo", "- Hijo"), base.replace("- Otro\n", "")]) {
    const { saved } = await save(source);
    assert.equal(saved, source);
    assert.equal(planExternalPageEdits(base, saved, blocks).kind, "divergent");
  }
});

const press = (source, at, key, typed = "", eol) => {
  let state = EditorState.create({ doc: source, selection: { anchor: at }, extensions: eol ? [EditorState.lineSeparator.of(eol)] : [] });
  const view = { get state() { return state; }, dispatch(transaction) { state = transaction.state ?? state.update(transaction).state; } };
  assert.equal(veraKeyBindings.find((binding) => binding.key === key).run(view), true);
  state = state.update({ changes: { from: state.selection.main.head, insert: typed } }).state;
  return state.sliceDoc();
};
const plan = (external) => planExternalPageEdits(base, external, blocks, "page:prueba", () => "block:nuevo");

test("Enter continúa el bloque con su sangría y VERA acepta lo escrito; Tab sigue literal", () => {
  const hijo = base.indexOf("Hijo") + 4, otro = base.indexOf("Otro") + 4;
  assert.equal(press(base, hijo, "Tab"), `${base.slice(0, hijo)}\t${base.slice(hijo)}`);
  for (const key of ["Enter", "Shift-Enter"]) {
    const nested = press(base, hijo, key, "más");
    assert.equal(nested, `${base.slice(0, hijo)}\n\t  más${base.slice(hijo)}`);
    assert.deepEqual(plan(nested), { kind: "ready", edits: [{ kind: "edit_block", block: "block:hijo", content: "Hijo\nmás\ncon segunda línea" }] });
  }
  assert.deepEqual(plan(press(base, otro, "Enter", "más")),
    { kind: "ready", edits: [{ kind: "edit_block", block: "block:otro", content: "Otro\nmás" }] });
  // Dos Enter seguidos dejan una línea vacía dentro del bloque, no un párrafo suelto.
  assert.equal(plan(press(press(base, otro, "Enter"), otro + 3, "Enter", "más")).kind, "ready");
  // Antes del primer bloque y delante de un bullet no hay bloque que continuar.
  assert.equal(press(base, 4, "Enter"), `${base.slice(0, 4)}\n${base.slice(4)}`);
  const bullet = base.indexOf("- Otro");
  assert.equal(press(base, bullet, "Enter"), `${base.slice(0, bullet)}\n${base.slice(bullet)}`);
  assert.equal(plan(press(base, bullet, "Enter")).kind, "ready");
  // El salto respeta el fin de línea del documento.
  const crlf = base.replace(/\n/g, "\r\n");
  assert.equal(press(crlf, otro, "Enter", "más", "\r\n"), press(base, otro, "Enter", "más").replace(/\n/g, "\r\n"));
});

test("el aviso de borrador coincide con lo que VERA no puede relacionar", () => {
  const body = base.trimEnd();
  for (const [tail, line] of [
    ["\nmás texto", 8], ["\n\nUn párrafo nuevo", 9], ["\n\n## Sección", 9],
    ["\n* Nuevo", 8], ["\n1. Nuevo", 8], ["\n \n- Nuevo", 8],
  ]) {
    assert.deepEqual(parseVeraPage(body + tail).issues, [line], tail);
    assert.equal(plan(body + tail).kind, "divergent", tail);
  }
  // VERA recorta los espacios finales: una línea en blanco al cierre no cuenta.
  assert.deepEqual(parseVeraPage(`${body}\n \n`).issues, []);
  assert.equal(plan(`${body}\n \n`).kind, "ready");
  // Mezclar sangrías rompe la profundidad de los bloques que ya existían.
  const mixed = `${body}\n  - Nieto\n`;
  assert.ok(parseVeraPage(mixed).issues.length > 0);
  assert.equal(plan(mixed).kind, "divergent");
  assert.ok(parseVeraPage("- Raíz\n\t\t- Salto\n\t- Hijo\n").issues.includes(2));
  for (const accepted of [base, `${body}\n- Nuevo\n`, `${body}\n\t- Nieto\n`, `${body}\n  más texto\n\n\n`, `${body}\n\n  tras línea vacía\n`]) {
    assert.deepEqual(parseVeraPage(accepted).issues, [], accepted);
    assert.equal(plan(accepted).kind, "ready", accepted);
  }
});

test("ediciones de CodeMirror preservan fines de línea mixtos, tabs y sintaxis ajena fuera del tramo editado", () => {
  const source = "tipo:: nota\r\n\n- Raíz\r  color:: azul\n\t- Hijo\r\n\t  {{desconocida}}\n";
  const state = EditorState.create({ doc: source });
  assert.equal(applyVeraChanges(source, state.changes([])), source);
  const at = state.doc.toString().indexOf("Raíz");
  const last = state.doc.toString().indexOf("Hijo");
  const changes = state.changes([{ from: at, to: at + 4, insert: "Raíz corregida" }, { from: last, to: last + 4, insert: "Hijo editado" }]);
  const expected = source.replace("Raíz", "Raíz corregida").replace("Hijo", "Hijo editado");
  assert.equal(applyVeraChanges(source, changes, "\r\n"), expected);
});

test("editar un bloque desde la vista previa aplica sólo los caracteres cambiados a la fuente original", () => {
  let raw = base.replace("nota\n", "nota\r\n").replace("color:: azul\n", "color:: azul\r");
  const original = raw;
  let state = EditorState.create({ doc: raw });
  const block = parseVeraPage(state.doc.toString()).blocks[0];
  let options;
  const doc = { format: "vera", ed: {
    getDoc: () => state.doc.toString(),
    getView: () => ({ dispatch(input) {
      const transaction = state.update(input);
      raw = applyVeraChanges(raw, transaction.changes);
      state = transaction.state;
    } }),
  } };
  const source = read("../ui/block-edit.js");
  const start = source.indexOf("export function beginBlockEdit");
  runInNewContext(`${source.slice(start, source.indexOf("\n}\n", start) + 3).replace("export function", "function")}\nbeginBlockEdit(doc, el, {}, {dark:false, onExit(){}})`, {
    doc, el: { dataset: { from: block.from, to: block.to }, tagName: "DIV", closest: () => null, replaceWith() {} },
    caretFor: () => 0, exitBlockEdit() {},
    document: { createElement: () => ({ addEventListener() {} }) },
    createMarkdownEditor: (input) => { options = input; return { setSelection() {} }; },
  });
  assert.equal(options.format, "vera");
  const inline = EditorState.create({ doc: options.doc });
  const at = inline.doc.toString().indexOf("Raíz") + 4;
  const edit = inline.update({ changes: { from: at, insert: " corregida" } });
  options.onChange(edit.state.doc.toString(), edit.changes);
  assert.equal(raw, original.replace("Raíz", "Raíz corregida"));
});

test("Guardar como deja una copia libre y transferir conserva el manifiesto sin mutarlo", async () => {
  const { doc, saved } = await save(base, true);
  assert.equal(saved, base);
  assert.equal(doc.veraManifest, null);
  assert.equal(doc.format, "markdown");
  const payload = transferableTab({ veraManifest: manifest, ed: { serialize: () => ({}), getScroll: () => ({}) } }, "split");
  assert.deepEqual(payload.veraManifest, manifest);
});
