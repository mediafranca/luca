// VERA external editing, pinned to mediafranca/vera@166b150c (PR #295).
// Parse for presentation only: saving always uses the editor's original source.
export function readVeraManifest(source) {
  try {
    const manifest = JSON.parse(source);
    return manifest?.version === 1 && manifest.target?.kind === "page_markdown"
      ? manifest : null;
  } catch { return null; }
}

const property = (text) => {
  const match = /^[ \t]*([A-Za-z0-9_-]+):: ?(.*)$/.exec(text);
  return match ? { key: match[1], value: match[2] } : null;
};
const gcd = (a, b) => b === 0 ? a : gcd(b, a % b);

// CodeMirror positions count CRLF as one character. Patch the authored source
// at those positions so untouched line endings also survive mixed-EOL files.
export function applyVeraChanges(source, changes, newline = "\n") {
  let raw = 0, position = 0, copied = 0, result = "";
  const offset = (target) => {
    while (position < target) {
      if (source[raw] === "\r" && source[raw + 1] === "\n") raw += 1;
      raw += 1;
      position += 1;
    }
    return raw;
  };
  changes.iterChanges((from, to, _fromB, _toB, inserted) => {
    const start = offset(from), end = offset(to);
    result += source.slice(copied, start) + inserted.toString().replace(/\n/g, newline);
    copied = end;
  });
  return result + source.slice(copied);
}

export function parseVeraPage(source) {
  const lines = [];
  let from = 0;
  for (const raw of source.match(/[^\r\n]*(?:\r\n|\r|\n|$)/g) || []) {
    if (!raw) continue;
    const text = raw.replace(/(?:\r\n|\r|\n)$/, "");
    lines.push({ raw, text, from, to: from + raw.length, line: lines.length + 1 });
    from += raw.length;
  }
  const indents = lines.flatMap(({ text }) => {
    const head = /^([ \t]+)- /.exec(text);
    return head ? [head[1].replace(/\t/g, "    ").length] : [];
  });
  const unit = indents.reduce(gcd, 0) || 4;
  const blocks = [], preamble = [];
  // Lines VERA's planner cannot place in its block tree; one is enough for it
  // to reject the whole draft. Mirrors projectedBlocks/projectedParents there.
  let issues = [], open = 0;
  let current = null;
  for (const line of lines) {
    const head = /^([ \t]*)- (.*)$/.exec(line.text);
    if (head) {
      const depth = head[1].replace(/\t/g, "    ").length / unit;
      if (!Number.isInteger(depth) || depth > open) issues.push(line.line);
      open = Math.floor(depth) + 1;
      current = {
        index: blocks.length, depth,
        indent: head[1], from: line.from, to: line.to, line: line.line,
        lines: [{ ...line, content: head[2] }],
      };
      blocks.push(current);
    } else if (current) {
      const prefix = `${current.indent}  `;
      if (line.text !== "" && !line.text.startsWith(prefix)) issues.push(line.line);
      current.lines.push({ ...line, content: line.text.startsWith(prefix) ? line.text.slice(prefix.length) : line.text });
      current.to = line.to;
    } else preamble.push(line);
  }
  // VERA trims trailing whitespace before parsing.
  const last = lines.reduce((found, { text, line }) => /\S/.test(text) ? line : found, 0);
  issues = issues.filter((number) => number <= last);
  return { source, lines, preamble, blocks, issues };
}

// A region retains its source range including bullets, continuation prefixes and
// properties. Inline editing replaces that exact range, never reconstructed HTML.
export function veraPreview(page, renderMarkdown, dom = document) {
  const root = dom.createElement("div");
  root.className = "vera-page";
  const properties = (entries, host) => {
    if (!entries.length) return;
    const dl = dom.createElement("dl");
    dl.className = "vera-properties";
    for (const { key, value } of entries) {
      const dt = dom.createElement("dt"), dd = dom.createElement("dd");
      dt.textContent = key;
      dd.textContent = value;
      dl.append(dt, dd);
    }
    host.append(dl);
  };
  const region = (host, lines, from, to, line) => {
    Object.assign(host.dataset, { from, to, line });
    const entries = [], content = [];
    let fence = false;
    for (const item of lines) {
      const text = item.content ?? item.text;
      if (/^\s*(```|~~~)/.test(text)) fence = !fence;
      const entry = !fence && property(text);
      if (entry) entries.push(entry);
      else content.push(text);
    }
    const body = dom.createElement("div");
    body.innerHTML = renderMarkdown(content.join("\n"));
    host.append(body);
    properties(entries, host);
  };
  if (page.preamble.length) {
    const host = dom.createElement("div");
    host.className = "vera-preamble";
    region(host, page.preamble, 0, page.preamble.at(-1).to, 1);
    root.append(host);
  }
  const tree = dom.createElement("ul");
  tree.className = "vera-blocks";
  tree.setAttribute("role", "list");
  root.append(tree);
  const stack = [];
  for (const block of page.blocks) {
    const li = dom.createElement("li"), host = dom.createElement("div");
    li.className = "vera-node";
    const bullet = dom.createElement("span");
    bullet.className = "vera-bullet";
    bullet.setAttribute("aria-hidden", "true");
    host.className = "vera-block-content";
    region(host, block.lines, block.from, block.to, block.line);
    li.append(bullet, host);
    const parent = Number.isInteger(block.depth) ? stack[block.depth - 1] : null;
    if (parent) {
      let children = parent.children;
      if (!children) {
        children = dom.createElement("ul");
        children.setAttribute("role", "list");
        parent.li.append(children);
        parent.children = children;
      }
      children.append(li);
    } else tree.append(li);
    stack.length = Math.max(0, Math.floor(block.depth));
    stack.push({ li, children: null });
  }
  return root;
}
