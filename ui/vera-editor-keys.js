import { insertNewline, insertTab } from "@codemirror/commands";

// Literal source edits: Markdown's Enter/Tab commands may change the block tree.
export const veraKeyBindings = [
  { key: "Enter", run: insertNewline },
  { key: "Shift-Enter", run: insertNewline },
  { key: "Tab", run: insertTab },
  { key: "Shift-Tab", run: () => true },
];
