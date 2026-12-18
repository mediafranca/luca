import { insertTab } from "@codemirror/commands";
import { EditorSelection, Text } from "@codemirror/state";

// VERA rejects the whole draft when a line after a bullet lacks the block's
// indent plus two spaces, so Enter has to carry that prefix. Before the first
// block, or at/before a bullet's marker, a plain newline is the valid edit.
export function veraContinuation(doc, pos) {
  const line = doc.lineAt(pos);
  for (let n = line.number; n >= 1; n -= 1) {
    const head = /^([ \t]*)- /.exec(doc.line(n).text);
    if (!head) continue;
    return n === line.number && pos - line.from < head[0].length ? "" : `${head[1]}  `;
  }
  return "";
}

const continueBlock = ({ state, dispatch }) => {
  dispatch(state.update(state.changeByRange(({ from, to }) => {
    const prefix = veraContinuation(state.doc, from);
    return {
      changes: { from, to, insert: Text.of(["", prefix]) },
      range: EditorSelection.cursor(from + 1 + prefix.length),
    };
  }), { scrollIntoView: true, userEvent: "input" }));
  return true;
};

// Tab stays literal: Markdown's list commands may change the block tree.
export const veraKeyBindings = [
  { key: "Enter", run: continueBlock },
  { key: "Shift-Enter", run: continueBlock },
  { key: "Tab", run: insertTab },
  { key: "Shift-Tab", run: () => true },
];
