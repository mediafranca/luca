# VERA compatibility fixture

`external-editing-166b150c.ts` is an unmodified snapshot of
[`packages/web/src/external-editing.ts`](https://github.com/mediafranca/vera/blob/166b150c9fb72b10ed428f65bd991246bc910682/packages/web/src/external-editing.ts)
from VERA PR #295. Tests compile it locally with the existing esbuild dependency
and use its actual acceptance planner as an independent compatibility oracle.

The page fixture and edit cases in `tests/vera-document.test.mjs` come from
[`packages/web/test/external-editing.test.ts`](https://github.com/mediafranca/vera/blob/166b150c9fb72b10ed428f65bd991246bc910682/packages/web/test/external-editing.test.ts).

The governing references at that same revision are:

- [`specs/external-editing.allium`](https://github.com/mediafranca/vera/blob/166b150c9fb72b10ed428f65bd991246bc910682/specs/external-editing.allium)
- [`packages/desktop/src/external-editing.ts`](https://github.com/mediafranca/vera/blob/166b150c9fb72b10ed428f65bd991246bc910682/packages/desktop/src/external-editing.ts)
- [`packages/web/src/external-editing-dialog.ts`](https://github.com/mediafranca/vera/blob/166b150c9fb72b10ed428f65bd991246bc910682/packages/web/src/external-editing-dialog.ts)

Luca never calls the planner to submit graph operations. It is test-only; the
application only reads the sibling manifest and saves the working source.
