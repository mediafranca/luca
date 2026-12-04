const CONTAINERS = new Set(["div", "section", "article", "aside", "main", "nav", "header", "footer", "details", "figure", "center", "blockquote", "table", "ul", "ol", "dl"]);

// Marked ends HTML tokens at blank lines. Keep explicit containers together so
// sanitizing/rendering each group cannot close their opening tag prematurely.
export function markdownRenderGroups(source, tokens) {
  const groups = [], stack = [];
  let group = null, position = 0;
  for (const token of tokens) {
    let at = source.indexOf(token.raw, position);
    if (at < 0) at = position;
    group ??= { from: at, tokens: [] };
    group.tokens.push(token);
    position = at + token.raw.length;
    if (token.type === "html") {
      const html = token.raw.replace(/<!--[\s\S]*?-->|<(script|style|pre|textarea)\b[^>]*>[\s\S]*?<\/\1\s*>/gi, "");
      for (const match of html.matchAll(/<(\/?)([a-z][\w:-]*)\b(?:[^<>"']|"[^"]*"|'[^']*')*>/gi)) {
        const tag = match[2].toLowerCase();
        if (!CONTAINERS.has(tag)) continue;
        if (match[1]) {
          const index = stack.lastIndexOf(tag);
          if (index !== -1) stack.length = index;
        } else if (!/\/\s*>$/.test(match[0])) stack.push(tag);
      }
    }
    if (!stack.length) {
      groups.push({ ...group, to: position, raw: source.slice(group.from, position) });
      group = null;
    }
  }
  if (group) groups.push({ ...group, to: position, raw: source.slice(group.from, position) });
  return groups;
}
