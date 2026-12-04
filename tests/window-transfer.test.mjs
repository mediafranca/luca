import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import { isDisposableBlank, transferableTab } from "../ui/window-transfer.js";

const app = readFileSync(new URL("../ui/app.js", import.meta.url), "utf8").replace(/\r\n/g, "\n");

test("soltar una pill en otra ventana solicita mover el documento al origen", async () => {
  const handlers = {}, calls = [];
  const start = app.indexOf('document.addEventListener("dragover"');
  const source = app.slice(start, app.indexOf("\nfunction replaceTabOrder", start));
  runInNewContext(source, {
    document: { addEventListener: (name, handler) => { handlers[name] = handler; } },
    TAURI: { event: { emitTo: async (...args) => calls.push(args) } },
    draggedTabId: null, windowLabel: "editor-2", alert: assert.fail,
  });
  const dataTransfer = {
    types: ["application/x-luca-tab"],
    getData: () => JSON.stringify({ source: "main", id: 1 }),
  };
  let prevented = 0;
  const event = { dataTransfer, preventDefault: () => prevented++, stopPropagation() {} };
  handlers.dragover(event);
  assert.equal(dataTransfer.dropEffect, "move");
  await handlers.drop(event);
  assert.equal(prevented, 2);
  assert.deepEqual(JSON.parse(JSON.stringify(calls)), [["main", "move-tab-request", { id: 1, target: "editor-2" }]]);
  await handlers.drop({ ...event, dataTransfer: { types: ["text/plain"] } });
  assert.equal(calls.length, 1, "un arrastre de texto ajeno no mueve documentos");
});

test("la solicitud mueve el documento correcto y un fallo conserva el origen", async () => {
  const doc = { id: 1, dirty: true }, calls = [];
  const start = app.indexOf('thisWindow.listen("move-tab-request"');
  const source = app.slice(start, app.indexOf('\n  thisWindow.listen("gather-tabs"', start));
  let handler;
  runInNewContext(source, {
    thisWindow: { listen: (_, callback) => { handler = callback; } },
    docs: [doc], windowLabel: "main",
    moveTabToWindow: async (...args) => calls.push(args), alert: assert.fail,
  });
  handler({ payload: { id: 1, target: "editor-2" } });
  assert.equal(calls[0][0], doc);
  assert.equal(calls[0][1], "editor-2");
  handler({ payload: { id: 7, target: "editor-2" } });
  handler({ payload: { id: 1, target: "main" } });
  assert.equal(calls.length, 1);

  const moveStart = app.indexOf("async function moveTabToWindow(");
  const moveSource = app.slice(moveStart, app.indexOf("\nfunction closeEmptiedWindow", moveStart));
  const context = {
    doc, docs: [doc], document: { body: { dataset: { mode: "split" } } },
    transferableTab: () => ({ dirty: true }),
    TAURI: { core: { invoke: async () => { throw new Error("destination closed"); } } },
    closeDoc: assert.fail,
  };
  await assert.rejects(runInNewContext(`${moveSource}\nmoveTabToWindow(doc, "editor-2")`, context), /destination closed/);
  assert.equal(doc.movingWindow, false, "un fallo permite reintentar");
});

test("drop y dragend simultáneos transfieren una sola vez", async () => {
  const start = app.indexOf("async function moveTabToWindow(");
  const source = app.slice(start, app.indexOf("\nfunction closeEmptiedWindow", start));
  const doc = {}, docs = [doc], calls = [];
  const context = {
    doc, docs, document: { body: { dataset: { mode: "split" } } },
    transferableTab: () => ({ editorState: { doc: "sin guardar" } }),
    TAURI: { core: { invoke: async (command) => { calls.push(command); await Promise.resolve(); } } },
    closeDoc: async () => docs.splice(0), newDoc() {}, closeEmptiedWindow() {},
  };
  await runInNewContext(`${source}\nPromise.all([moveTabToWindow(doc, "editor-2"), moveTabToWindow(doc, "editor-2")])`, context);
  assert.deepEqual(calls, ["transfer_tab"]);
  assert.equal(docs.length, 0);
});

test("la transferencia conserva todo el estado editorial observable", () => {
  const editorState = { doc: "borrador", selection: { ranges: [{ anchor: 3, head: 7 }] }, history: { done: [1] } };
  const payload = transferableTab({
    path: "/texto.wiki",
    dirty: true,
    lastMtime: 42,
    formatSelection: "wikitext",
    lineEnding: "CRLF",
    ed: { serialize: () => editorState, getScroll: () => ({ top: 90, left: 2 }) },
  }, "rendered");
  assert.deepEqual(payload, {
    path: "/texto.wiki",
    dirty: true,
    lastMtime: 42,
    formatSelection: "wikitext",
    lineEnding: "CRLF",
    editorState,
    scroll: { top: 90, left: 2 },
    mode: "rendered",
    veraManifest: null,
  });
});

test("sólo la pestaña inicial completamente vacía se puede reemplazar", () => {
  assert.equal(isDisposableBlank({ path: null, dirty: false, ed: { getDoc: () => "" } }), true);
  assert.equal(isDisposableBlank({ path: null, dirty: true, ed: { getDoc: () => "" } }), false);
  assert.equal(isDisposableBlank({ path: null, dirty: false, ed: { getDoc: () => "texto" } }), false);
});
