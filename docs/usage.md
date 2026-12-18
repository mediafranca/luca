# Luca user guide

Luca is a local Markdown and Wikitext editor. The text of the file is always
the source of truth: the preview, the formatting bar and the table editor
change ordinary markup, and Luca adds no metadata of its own when saving.

## Create, open and save

| Action | macOS | Windows and Linux |
| --- | --- | --- |
| New document | `⌘N` | `Ctrl+N` |
| Open | `⌘O` | `Ctrl+O` |
| Save | `⌘S` | `Ctrl+S` |
| Save As | `⌘⇧S` | `Ctrl+Shift+S` |
| Close tab | `⌘W` | `Ctrl+W` |
| Export PDF | `⌘E` | `Ctrl+E` |
| Preferences | `⌘,` | `Ctrl+,` |

Opening a file creates a tab. If the same path is already open, Luca activates
that tab instead of duplicating it. A new window starts with an empty document.
Closing a tab with unsaved changes asks for confirmation first, and so does
closing a window: each of its unsaved tabs is confirmed in turn.

Saving writes a temporary file first and then replaces the target. Before
overwriting, Luca compares the modification time it knows with the one on disk
and warns if another program changed the file.

Images and other media with relative paths are resolved against the folder of
the saved file. A new document has no base folder yet; save it first if the
preview needs relative resources.

## Tabs and opening from other programs

Open documents appear as navigation pills with a close button. They wrap onto
new rows when the window is full, keeping the editor within the window width.

Drag tabs to reorder them, or move the active tab with `Alt+Shift+←` and
`Alt+Shift+→`. Text, pending changes, history, selection, cursor and scroll
belong to each document and are kept when switching or moving a tab.

Luca runs as a single process that can have several windows. Opening one or
more files from the system, or running the program again, hands those files to
the running instance; if a path is already open, the window that holds it is
restored and focused. When the opening is what starts Luca, the previous
session is restored first and the requested file ends up active.

The `luca` command:

```text
luca page.md notes.md
luca --new
luca --help
luca --version
```

Use `--` before a path that starts with a hyphen. Repeated paths activate the
existing tab. Whether the command is installed depends on the installer; see
the [README](../README.md#command-line).

**File ▸ Open Recent** keeps up to twenty paths, without duplicates, and can be
cleared. On launch, Luca restores the tabs of the previous session; turn this
off in **Preferences ▸ General** to start with an empty document. For unsaved
or untitled documents it keeps a local recovery snapshot, which never
overwrites the file. Drafts longer than 2 million characters are not copied
into the WebView's storage. While you type, the session is saved after a
one-second pause, and immediately when the window loses focus or closes.

### Several windows

`⌘⇧N` / `Ctrl+Shift+N` creates a window. **Window ▸ Move Tab to New Window**
(`⌘⇧M` / `Ctrl+Shift+M`) detaches it. Drag a document pill into another Luca
window to move it there, or drop it outside Luca's windows to create a new one.
**Gather All Windows** moves every tab into the current window. The transfer keeps
unsaved text, history, selection and multiple cursors, scroll, format and view
mode and VERA draft context. A path has a single owner: opening it from another
window focuses the window that already holds it.

Links to local Markdown, Wikitext and text files in the preview open in another
tab of the same Luca window, preserving split or rendered view. Relative links
resolve against the current file's folder; links to headings scroll there.
If the file is already open, Luca activates its existing tab, preserving unsaved
changes. A file owned by another window focuses that window. Web links open in
the system browser, and links within the current document stay in that view.

Closing the last tab of a window closes the window. On macOS the main window is
only hidden and the app stays in the menu bar; on other systems the app quits
when no window is left.

## Views

- **Source** (`⌘1` / `Ctrl+1`) shows only the editor.
- **Split** (`⌘2` / `Ctrl+2`) shows the editor and the rendered projection.
  Drag the divider to change the proportion.
- **Rendered** (`⌘3` / `Ctrl+3`) shows only the projection.
- **Zen** (`⌘⇧Z` / `Ctrl+Shift+Z`) hides the surroundings to focus attention.
  The bar comes back when the pointer nears the top.

In the split and rendered views, click a block of the projection to edit its
markup in place. When you leave the block, the change is already in the source
document. The preview never replaces the file or is saved over it.

In split view, editor and preview scroll together in both directions, matched
by the source line of each block.

HTML containers such as `<div align="center">` retain their contents across
blank lines, including Markdown headings, paragraphs and images. The complete
container is sanitised together; scripts, event handlers and forbidden styles
remain disabled.

## Document format

### VERA drafts

A sibling `manifest.json` with `version: 1` and `target.kind: "page_markdown"`
activates native VERA editing, regardless of the source file's extension. A
`.vera` file without that manifest is ordinary Markdown. The status bar shows
**VERA** and **Draft · accept in VERA**.

The preview presents page and block properties (`key:: value`) and the ordered
block tree, with VERA-style threading between parents, children and siblings.
Clicking a block edits its literal source, including its bullet,
continuation prefixes and properties. Enter continues the current block with
the indent VERA requires (the block's indent plus two spaces); it never creates
a bullet, so a new block is typed as `- ` at its level. Tab inserts a literal
tab. The status bar warns when a line falls outside every block, because VERA
would reject the whole draft. The generic formatting and table tools
are hidden in this mode because they can rewrite structural Markdown.

Saving writes the working source, preserving unknown syntax, properties,
indentation and the positional relationship to `stableBlockIds`. The sibling
manifest is read-only. New blocks can be authored, but only VERA's reconciler
assigns their identities and accepts them into the graph. **Save As** produces
a free copy without copying or retargeting the manifest.

Compatibility is tested against VERA
[`166b150c` (PR #295)](https://github.com/mediafranca/vera/pull/295), including
its page-editing fixtures and actual acceptance planner. The pinned references
are listed in [the compatibility fixture](../tests/fixtures/vera/README.md).

### Other documents

The status bar lets you choose **Automatic by extension**, **Markdown**,
**Wikitext** or **Plain text** for each tab. Automatic reads `.md` and
`.markdown` as Markdown, `.wiki`, `.wikitext` and `.mw` as Wikitext
(MediaWiki), and `.txt` as plain text, whose preview is the text as is. Files
with no known extension open as Markdown; new documents use the format chosen
in Preferences.

An explicit choice is remembered per path in Luca's local state. If it does not
match the extension a warning appears, but Luca still saves and never converts
the content. In a document without a path, the choice stays with the tab and
is attached to the path when saved.

Wikitext offers source editing with highlighting for headings, emphasis,
lists, links, templates, parameters, comments, tables, tags and references. The
toolbar and the table editor emit the markup of the active format: in Wikitext
they insert `'''bold'''`, `''italic''`, `== headings ==`, `*` and `#` lists,
`<blockquote>`, `<pre>`, `[https://… text]` links and `{| … |}` tables. Task
lists have no Wikitext equivalent and their button is hidden. Plain text has
no markup and the toolbar is hidden.

The Wikitext preview uses the `action=parse` API of the HTTPS wiki chosen in
**Preferences ▸ Wikis**, where wikis can be added or removed; Casiopea is the
initial one. Luca shows which wiki was used and whether the preview is
updating, current, cached, offline or failed. The returned HTML is sanitised
before insertion and the request reuses no browser cookies. Rapid changes are
grouped and stale responses discarded. Editing and saving keep working without
a network. Optionally, the preview can use the wiki's own CSS, isolated from
the rest of the interface.

## Multiple selections

`⌘D` or `Ctrl+D` adds the next occurrence of the selected text. Repeat it to
add more matches. Without a selection, the editor takes the word under the
cursor. Typing, deleting or pasting applies to every cursor. The same action is
in the **Edit** menu.

## Find, navigate and discover commands

- `⌘F` / `Ctrl+F` opens find and replace.
- `⌘⇧L` / `Ctrl+Shift+L` selects every match of the search.
- `⌘⌥G` / `Ctrl+Alt+G` goes to a line.
- `⌘⇧P` / `Ctrl+Shift+P` opens the palette, which searches by name or shortcut.
- `F1` shows the full shortcut reference.

The palette, the menus and the visible controls run the same actions; nothing
is reserved for whoever remembers a shortcut.

The **heading outline** is a side panel to the left of the source, off by
default. Turn it on with the toolbar button, the View menu or the palette; it
lists Markdown or Wikitext headings and moves the cursor to the chosen one.
Drag its divider to change its width. The status bar shows line, column, UTF-8
encoding, the original line ending (`LF`, `CRLF` or `CR`), the interpreted
format and, for Wikitext, the state of its preview.

## Formatting bar

The bar acts on the selection or inserts an empty structure at the cursor. It
includes:

- paragraph and headings H1–H6;
- bold, italic, strikethrough, underline, superscript, subscript and inline code;
- quote, bulleted or numbered lists, tasks and code block;
- Markdown link, internal link `[[page]]`, footnote and table.

### Footnotes

**Footnote** (`⌘⌥F` / `Ctrl+Alt+F`, also in the **Edit** menu and the palette)
writes the `[^n]` reference after the cursor or selection, with the next free
number, adds `[^n]: ` at the end of the document and leaves the cursor there to
write the note. Undo reverts both at once. In Wikitext it inserts
`<ref></ref>` in place and the wiki moves it to the foot.

In the preview the reference is a superscript linking to its note, and each
note has a ↩ back to the reference. Notes are numbered in order of reference;
named labels (`[^source]`) work too. Luca never renumbers or moves the notes in
the file: if you delete one, the others keep their labels. A reference without
a definition stays as text.

Underline, superscript, subscript and internal links are readable extensions
that not every Markdown processor understands. Luca preserves any syntax it
does not understand.

## Table editor

With the cursor inside a Markdown or Wikitext table, the table button opens it
in a two-dimensional editor. Outside a table it creates a new one with three
columns and three rows.

The editor can:

- add and remove rows or columns;
- use the first row or first column as a header;
- align each column left, centre or right;
- apply bold, italic, code and links inside a cell;
- paste tab-separated cells and newline-separated rows, as copied from Excel or
  Google Sheets;
- copy a tabular region to paste back into a spreadsheet.

Saving the dialog replaces only the table's range in the document. Cancelling
leaves it untouched.

## Mermaid

A fenced block with the `mermaid` language is drawn as a diagram:

````markdown
```mermaid
flowchart LR
  Idea --> Text --> Publication
```
````

Luca ships Mermaid and the ELK, tidy-tree and ZenUML engines as local
resources. When a diagram is invalid, the preview shows the error without
changing the original fence. Luca only interprets `mermaid` fences; other
fenced blocks are shown as code.

## Links

`http` and `https` links in the preview and in **About Luca** open in the
default browser. `#section` fragments navigate within the current document.
Luca never uses its window as a web browser.

Local file links follow the rules under [Several windows](#several-windows):
they open in another tab and retain the caller's split or rendered view.

## PDF export

**Export PDF** (`⌘E` / `Ctrl+E`) renders the current document with a light
palette for paper, then restores the screen theme. The suggested PDF filename
uses the document's basename with `.pdf`; an untitled document uses the
translated untitled name. The system print dialog controls the final location
and filename. On systems that use the WebView print fallback, naming depends
on that system's print dialog.

## Appearance and preferences

Luca follows the system's light or dark mode, or a scheme you choose, and lets
you adjust interface, code and reading tokens separately: typefaces, sizes and
colours. The bundled fonts are local. After they load, the editor re-measures
the text to keep cursor and lines aligned.

Graphic values are kept in **named designs**. The design list shows which one
is active, and every graphic change applies to it. Designs can be created,
duplicated, renamed, deleted (with confirmation; the last one cannot be
removed), exported and imported as JSON. Importing adds the file as a new
design and makes it active, without overwriting the one in use; a repeated name
is numbered. Only known token names and safe values are accepted. The light or
dark scheme belongs to the device and does not travel in the exported file.

Preferences also hold the Mermaid theme and the interface language (Spanish or
English, following the system by default; a system in another language gets
English).

**Export Diagnostics…** saves technical information and tab counts without
text, document names or paths, recent files, credentials, wiki address or
design tokens. See the [privacy and connectivity policy](privacy.md).

## Updates

**Luca ▸ Check for Updates…** asks GitHub for the latest release and installs
it only if it is signed with the updater key whose public half ships inside
Luca. Luca never checks or installs on its own. Installing closes no tabs: Luca
offers to restart only when there is a single window and no unsaved document;
otherwise the new version starts the next time Luca opens. On Linux, `.deb` and
`.rpm` updates ask for the administrator password.

## Linux packages

The `.deb` and `.rpm` packages integrate with the application menu, the icon
and whatever file associations the desktop supports. The AppImage is the
portable package: it runs without installation, but permanent integration of
icons, menus and associations depends on the desktop or an AppImage
integration tool.

## Current limits

- The Wikitext preview depends on the syntax, templates and extensions of the
  configured wiki; it is not meant to be a universal parser.
- Luca does not convert documents or normalise line endings.
- The browser build is useful for reviewing the interface, but it does not
  reproduce Tauri's dialogs, menus, associations, system opening or native
  writing.
- Each platform's installers must be tested on that platform.
