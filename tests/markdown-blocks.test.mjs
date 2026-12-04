import test from "node:test";
import assert from "node:assert/strict";
import { marked } from "marked";
import { markdownRenderGroups } from "../ui/markdown-blocks.js";

const groups = (source) => markdownRenderGroups(source, marked.lexer(source))
  .filter((group) => group.tokens.some((token) => token.type !== "space"));

test("mantiene div align=center alrededor de párrafos, imágenes y encabezados separados por líneas vacías", () => {
  const centered = '<div align="center">\n\n# Título\n\n![Logo](logo.svg)\n\nTexto centrado\n\n</div>\n\n';
  const source = `Antes\n\n${centered}Después\n`;
  const result = groups(source);
  assert.equal(result.length, 3);
  assert.equal(result[1].raw, centered);
  const html = marked.parser(result[1].tokens);
  assert.match(html, /^<div align="center">[\s\S]*<h1>Título<\/h1>[\s\S]*<img[^>]+>[\s\S]*<p>Texto centrado<\/p>[\s\S]*<\/div>/);
  assert.equal(source.slice(result[1].from, result[1].to), centered);
});

test("los contenedores anidados se conservan y no absorben el bloque siguiente", () => {
  const source = '<div align="center">\n\n<section>\n\nInterior\n\n</section>\n\n</div>\n\nFuera';
  const result = groups(source);
  assert.equal(result.length, 2);
  assert.match(marked.parser(result[0].tokens), /<div align="center">[\s\S]*<section>[\s\S]*Interior[\s\S]*<\/section>[\s\S]*<\/div>/);
  assert.equal(result[1].raw, "Fuera");
});

test("no cuenta etiquetas dentro de código, comentarios, pre ni atributos entre comillas", () => {
  for (const interior of [
    '```html\n<div>\n```',
    '<!-- <div> -->',
    '<pre><div>literal</pre>',
    '<span title="<div>">atributo</span>',
  ]) {
    const source = `<div align="center">\n\n${interior}\n\n</div>\n\nFuera`;
    const result = groups(source);
    assert.equal(result.length, 2, interior);
    assert.equal(result[1].raw, "Fuera");
  }
});

test("los rangos conservan definiciones omitidas por el lexer y los enlaces siguen resueltos", () => {
  const source = '<div align="center">\n\n[enlace][id]\n\n[id]: https://example.org\n\n</div>\n';
  const [group] = groups(source);
  assert.equal(group.raw, source);
  assert.equal(source.slice(group.from, group.to), source);
  assert.match(marked.parser(group.tokens), /href="https:\/\/example.org"/);
});

test("Markdown normal conserva sus bloques independientes", () => {
  const source = '# Título\n\nPárrafo\n\n- Uno\n- Dos\n';
  assert.deepEqual(groups(source).map((group) => group.tokens[0].type), ["heading", "paragraph", "list"]);
});
