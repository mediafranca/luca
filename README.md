<div align="center">

<img src="icon.png" width="120" alt="Luca">

# Luca

Desktop Markdown and Wikitext editor

</div>

> **Spanish documentation:** Luca's living documentation is at
> **[vera.mediafranca.net/luca](https://vera.mediafranca.net/luca/)**.

Luca is a Markdown and Wikitext editor for macOS, Windows and Linux. It saves
`.md`, `.markdown`, `.wiki`, `.wikitext`, `.mw` and `.txt` files without adding
anything to them: no identifiers or metadata. Saving writes the document's
source text, preserves its line-ending convention and keeps syntax Luca does
not understand. The preview is never saved over the source.

VERA drafts have a native editing mode, detected by a sibling `manifest.json`
with `version: 1` and `target.kind: "page_markdown"`. The extension alone does
not activate it. Luca edits the local draft; acceptance into the graph happens
explicitly in VERA. See [VERA drafts](docs/usage.md#vera-drafts).

It is made for writing long texts (chapters, reports, wiki pages, research
notes) that are later published elsewhere. That is why the preview is a
**projection** of the text and never a replacement for it: Mermaid diagrams are
drawn, but the file keeps their code; footnotes are numbered on screen, but
their labels are left untouched.

- [User guide](docs/usage.md): modes, shortcuts, tables, diagrams, preferences,
  opening from the system or the command line.
- [Privacy and connectivity](docs/privacy.md): what stays on the device and
  when Luca uses the network.
- [Performance baseline](docs/performance.md) and
  [distribution](docs/distribution.md).


![Luca](./assets/luca-01.png)

## Download

[Latest release](https://github.com/mediafranca/luca/releases/latest). Under
**Assets**, choose the file for your system:

| System | File |
| --- | --- |
| macOS (Apple Silicon and Intel) | `Luca_x.y.z_universal.dmg` |
| Windows | `Luca_x.y.z_x64-setup.exe` or `.msi` |
| Linux | `.AppImage`, `.deb` or `.rpm` |

From 0.7.8 on, **Luca ▸ Check for Updates…** downloads and installs later
versions, verified against the updater key built into the app.

Each release includes `checksums-*.txt` files with the size in bytes and the
SHA-256 of every installer, and a `.sigstore.json` bundle per installer. The
bundles are keyless Sigstore signatures made by the release workflow, and
GitHub stores a provenance attestation for each file:

```sh
gh attestation verify FILE --repo mediafranca/luca \
  --signer-workflow mediafranca/luca/.github/workflows/release.yml
```

The macOS app carries an ad-hoc signature and is not notarised by Apple.
For a Gatekeeper quarantine block after installing the official release in
`/Applications`, remove the quarantine attribute in Terminal:

```bash
xattr -cr /Applications/Luca.app
```

"Open Anyway" in System Settings does not remove the quarantine attribute.

## What it does

### Writing

- CodeMirror 6 editor with Markdown and Wikitext highlighting, line numbers,
  find and replace, go to line and multiple selections (`⌘D` / `Ctrl+D` adds
  the next occurrence).
- A formatting bar that emits the syntax of the document's format: headings,
  emphasis, lists, quotes, links, code, tables and footnotes. Plain-text
  documents have no bar.
- A visual table editor for Markdown (`|`) and Wikitext (`{| … |}`) tables.
- Footnotes (`⌘⌥F`): in Markdown, the `[^n]` reference after the selection and
  its definition at the end of the document; in Wikitext, a `<ref>` in place.
- Command palette (`⌘⇧P`) and a shortcut reference grouped by menu (`F1`).
- Full-screen zen mode (`⌘⇧Z`).

### Reading and reviewing

- Three views: source, split and rendered (`⌘1`, `⌘2`, `⌘3`).
- In split view, editor and preview scroll together in both directions: the
  pane you move leads and the other follows block by block.
- In the rendered and split views, clicking a block opens its source in place,
  in the typeface of the rendered text.
- The preview only rebuilds the blocks that changed: diagrams and images you
  did not touch are not redrawn.
- Offline Mermaid diagrams, with the ELK, tidy-tree and ZenUML engines bundled,
  in strict mode: a diagram cannot run code.
- Images, audio and video with paths relative to the open file.
- Optional heading outline in a side panel.
- PDF export, always on light paper even when the screen is dark.
  The suggested filename uses the current document's name with `.pdf`.
- Local file links open in another document tab, retaining split or rendered
  view. Web links open in the default browser.
- HTML containers such as `<div align="center">` keep their contents together,
  including headings, images and paragraphs separated by blank lines.

### Organising work

- Documents in wrapping navigation pills, each with a close button and its own
  editor, history, cursor and scroll.
  Reopening a path activates the existing tab.
- A single process with one or more windows. Tabs can be reordered, moved to a
  new window, dragged into another existing Luca window and gathered back.
- Atomic saves (temporary file and rename) with a warning if another program
  changed the file since you opened it.
- Restorable session: tabs, the active document and unsaved drafts, which keep
  the modification time the file had when read, so external edits made while
  Luca was closed are detected. It can be turned off in Preferences.
- Recent files in **File ▸ Open Recent**.
- On macOS, closing the last tab leaves the app in the menu bar.

### Wikitext and MediaWiki

- Per-document format, detected by extension or chosen by hand.
- Preview against any MediaWiki with a public `api.php`, optionally with that
  wiki's CSS, isolated from the rest of the interface and following Luca's
  light or dark theme.
- The HTML returned by the wiki is sanitised with DOMPurify before display.

### Personalising

- Spanish and English interface, following the system or chosen by hand (`⌘,`).
- Named designs: typefaces, measures and light/dark colours, kept as a set
  that can be duplicated, renamed, deleted, exported and imported as JSON.
- Luca's own Mermaid palette or one of Mermaid's themes.
- Bundled fonts, no downloads: IBM Plex Sans, Serif and Mono, Source Serif 4,
  Roboto, Roboto Serif, Fira Code and JetBrains Mono.

## Command line

    luca page.md notes.md
    luca --new
    luca --help
    luca --version

If Luca is already running, files are handed to the existing instance and the
matching window is brought forward.

Whether the command exists depends on the installer:

| Installation | `luca` command available? |
| --- | --- |
| `.deb` / `.rpm` | Yes: they install `/usr/bin/luca`. |
| `.msi` (Windows) | Yes: the installer adds its folder to `PATH`. |
| `.dmg` (macOS) | No: the executable lives inside `Luca.app`. |
| `.AppImage` | No: nothing is installed outside the file. |
| `-setup.exe` (Windows) | No. |

On macOS and with the AppImage, **Preferences ▸ General ▸ Command line** offers
to install it: Luca creates a link in a folder that is already on your `PATH`
and that you can write to, without asking for a password and without changing
`PATH`. To do it by hand:

```sh
# Pick a folder on your PATH that you can write to.
ln -s /Applications/Luca.app/Contents/MacOS/luca /usr/local/bin/luca   # macOS
ln -s ~/Applications/Luca.AppImage ~/.local/bin/luca                   # AppImage
```

```powershell
# Windows, installed with -setup.exe: add the folder to your user PATH.
$luca = "$env:LOCALAPPDATA\Programs\Luca"
[Environment]::SetEnvironmentVariable(
  "Path", [Environment]::GetEnvironmentVariable("Path", "User") + ";$luca", "User")
```

## Principles

These guarantees steer every change. The verifiable detail lives in
[`specs/`](specs/), written in [Allium](https://github.com/mediafranca).

- **The text is the source of truth.** Luca saves what you wrote without
  normalising it, and preserves syntax it does not understand, including YAML
  and `key:: value` lines.
- **The preview is a projection.** It may draw, number and link, but it never
  rewrites the document.
- **Nothing is lost silently.** Closing with unsaved changes asks first; so does
  overwriting a file changed by another program.
- **Local first.** Everything works offline except the Wikitext preview, which
  only contacts the wiki you configure, and the update check, which only runs
  when you ask. Documents that embed HTTPS images also contact those hosts
  when the preview displays them.
- **Foreign content has no privileges.** HTML is sanitised, diagrams do not run
  code and a foreign `.md` file has no access to the app.

## Accessibility

Luca takes the [Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/),
level AA, as its reference. Its interface is HTML running in the system
WebView, so the web criteria apply directly. What is in place today is backed
by [`specs/accesibilidad.allium`](specs/accesibilidad.allium) and
[`tests/accessibility.test.mjs`](tests/accessibility.test.mjs):

- **Keyboard operation** (WCAG 2.1.1): tabs, commands, preferences and main
  actions can be reached and activated without a pointing device. Tabs move
  with the arrow keys, `Home` and `End`.
- **Visible focus** (2.4.7) and **focus order** (2.4.3): every interactive
  control shows a focus indicator. Closing a dialog, the palette or the
  preferences page returns focus to the control that opened it, and `Esc`
  closes them.
- **Name, role, value** (4.1.2): tabs, regions, dialogs, lists and controls
  expose roles and accessible names, and mark the selected item.
- **Language of page** (3.1.1): follows the interface language.
- **Adaptable presentation** (1.4.4, 1.4.12): typefaces, sizes, measures and
  colours are user preferences, with light and dark themes. The zen-mode
  toolbar animation honours the system's reduced-motion setting.

Not yet verified: there is no formal audit, colour contrast of the default
themes has not been measured, and screen-reader use (VoiceOver, NVDA, Orca) has
not been tested systematically. Accessibility problems are bugs: please report
them in the [issue tracker](https://github.com/mediafranca/luca/issues).

## Architecture

Luca is a [Tauri 2](https://v2.tauri.app) application: a native Rust process
that manages windows, menus and files, and a framework-free HTML, CSS and
JavaScript interface running in the system WebView (WebKit on macOS and Linux,
WebView2 on Windows). The app uses that system runtime instead of bundling a
separate browser engine.

```mermaid
flowchart LR
  subgraph OS["Operating system"]
    FS[("Files .md / .wiki")]
    OPEN["Finder · Explorer · CLI"]
  end

  subgraph RUST["Native process · src-tauri/src/main.rs"]
    IO["File I/O<br/>atomic save and mtime"]
    WIN["Windows and single instance"]
    MENU["Native menu"]
    CLI["luca command"]
  end

  subgraph WEB["WebView · ui/"]
    APP["app.js<br/>documents, tabs, modes"]
    ED["editor.src.js<br/>CodeMirror 6"]
    PV["Preview<br/>marked · DOMPurify · Mermaid"]
    BE["block-edit.js<br/>in-place editing"]
    TB["toolbar.js · table-editor.js"]
    I18N["i18n.js<br/>es / en"]
  end

  WIKI[("MediaWiki api.php")]

  OPEN --> WIN
  FS <--> IO
  APP -- "invoke: read_file, write_file, stat" --> IO
  WIN -- "launch-request event" --> APP
  MENU -- "menu event" --> APP
  I18N -- "set_menu_labels" --> MENU
  APP --> ED
  APP --> PV
  PV --> BE
  BE -- "block range" --> ED
  TB --> ED
  APP -- "parse_wikitext" --> IO
  IO -.-> WIKI
```

The editable text lives in CodeMirror. VERA drafts also keep the literal source
alongside it to preserve untouched mixed line endings. The preview, outline,
session and tab title are derived from the document.

### Opening a file from the system

A second instance never opens another app: it hands its paths to the one
already running, which notifies the frontend, which collects them.

```mermaid
sequenceDiagram
  participant U as User
  participant OS as Finder / CLI
  participant R as Luca (Rust)
  participant W as WebView (app.js)

  U->>OS: double-click chapter.md
  OS->>R: RunEvent::Opened or second instance
  R->>R: queues the path
  R-->>W: launch-request event
  W->>R: invoke take_opened_files
  R-->>W: [path]
  alt path already open
    W->>W: activates its tab
  else new path
    W->>R: invoke read_file + stat
    R-->>W: text and mtime
    W->>W: new tab with its own editor
  end
```

### Saving without losing anything

```mermaid
flowchart LR
  A["⌘S"] --> B{"Has a path?"}
  B -- no --> C["Save As dialog"]
  B -- yes --> D["stat: current mtime"]
  C --> F
  D --> E{"Changed since<br/>it was read?"}
  E -- yes --> Q{"Overwrite?"}
  Q -- no --> X["Disk untouched"]
  Q -- yes --> F
  E -- no --> F["write_file:<br/>temporary + atomic rename"]
  F --> G["New mtime stored,<br/>tab marked clean"]
```

### From text to preview

The preview is rebuilt after a short pause in typing and only touches what
changed.

```mermaid
flowchart LR
  T["Editor text"] --> L["marked.lexer<br/>top-level tokens"]
  L --> G["Group open HTML containers<br/>across blank lines"]
  G --> H["Sanitised HTML per group<br/>+ source line and range"]
  H --> R{"Same HTML as<br/>last render?"}
  R -- yes --> K["Node kept<br/>with its diagram and images"]
  R -- no --> P["Prepared off-DOM:<br/>local media, Mermaid, tables"]
  K --> D["Only nodes that moved<br/>are inserted"]
  P --> D
  D --> S["Scroll in step<br/>by source lines"]
```

Each rendered block carries the line and range of the text it came from. That
mark feeds three things: synchronised scrolling, in-place editing (which
replaces only that range of the document) and the table-editing button.
VERA drafts use their manifest-aware block tree instead of this generic
Markdown grouping, retaining properties and positional block identities.

### Source map

| File or folder | Responsibility |
| --- | --- |
| `ui/app.js` | Documents and tabs, opening and saving, preview, modes, preferences and IPC with Tauri. |
| `ui/editor.src.js` | CodeMirror 6 editor API, themes and font measurement. Bundled with esbuild. |
| `ui/block-edit.js` | Block editing in the rendered view. |
| `ui/toolbar.js`, `ui/table-editor.js` | Formatting bar and visual table editor, per document format. |
| `ui/format-syntax.js` | Syntax per format (inline, headings, lists, blocks, links). |
| `ui/markdown-table.js`, `ui/wikitext-table.js` | Reading and writing tables over one shared model. |
| `ui/footnotes.js` | Footnote insertion and its marked extension. |
| `ui/preview-behavior.js` | Links, anchors, wiki CSS and the scroll-in-step calculation. |
| `ui/markdown-blocks.js` | Groups Markdown tokens within HTML containers for complete sanitisation and source mapping. |
| `ui/vera-document.js`, `ui/vera-editor-keys.js` | VERA manifest detection, literal-source preservation, block tree, properties and editing keys. |
| `ui/window-transfer.js` | Document state carried between windows, including unsaved drafts and VERA manifests. |
| `ui/session-state.js`, `ui/settings-state.js` | Restorable session, recent files, designs and settings migration. |
| `ui/i18n.js` | Interface catalogue (es/en). The app's only source of text, native menu included. |
| `ui/index.html` | DOM, styles, design tokens, local fonts, modes, zen and print. |
| `src-tauri/src/main.rs` | File I/O, windows, native menu, single instance, CLI and opening from the system. |
| `src-tauri/tauri.conf.json` | Packaging, CSP, window and file associations. |
| `scripts/vendor.mjs` | Copies runtime dependencies and bundles CodeMirror. |
| `specs/*.allium` | Behaviour contracts. |

## Building from source

Requires [Rust](https://rustup.rs), the Tauri 2 CLI and
[Node.js](https://nodejs.org).

```bash
npm ci
cargo tauri dev      # development
cargo tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

Tauri's hooks run `npm run vendor`, which always rebuilds `ui/vendor/` (not
versioned). The local build disables updater artifacts because the signing
private key belongs to release CI. See [distribution](docs/distribution.md)
for signed releases and [contributing](CONTRIBUTING.md#development-environment)
for prerequisites.

Verification commands (CI runs the Node checks, Rust formatting and compilation
on all three platforms):

```sh
npm ci
npm test                                         # Node tests + packaging
cargo fmt --check --manifest-path src-tauri/Cargo.toml
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml  # Rust tests
allium check specs/                              # specs, if you have the CLI
```

Passing tests do not prove the app works: changes that touch the interface are
checked by opening Luca in Tauri. Tagging `vX.Y.Z` triggers
`.github/workflows/release.yml`, which builds and publishes the installers for
all three platforms.

Contributing: [CONTRIBUTING.md](CONTRIBUTING.md). Dependencies and licences:
[THIRD_PARTY.md](THIRD_PARTY.md).

## Roadmap

### Next: writing flow

- **Highlight the active block** in the preview, following the cursor.
- **Auto-close** `**`, `` ` ``, `[]` and `()` when typing over a selection.
- **Continue lists** on Enter and leave them on an empty Enter.
- **Paste a URL over a selection** to turn it into a link.
- Realign scrolling when an image finishes loading after the render.

### Next: robustness

- **Smoke test of the native app**: initial document, keyboard input, open,
  save and toolbar present. Today this check is manual, and it is the one that
  has been missed the most.
- **A single command dispatcher** for menu, keyboard and palette, with open and
  save tests.
- Translate `luca --help`, which is still only in Spanish.
- Gather windows reporting every failure, not just the first.
- `PATH` parity between the Windows `-setup.exe` installer and the `.msi`.

### Distribution

- **Windows code signing** through a free signing programme for open-source
  projects.
- **Homebrew cask.** Validate installation from the project's tap, including
  Gatekeeper quarantine and file associations. See
  [docs/distribution.md](docs/distribution.md).

### Open questions

Questions left open in the specs, waiting for a concrete need:

- A rendered preview when pressing Space in each system's file browser (Quick
  Look on macOS, Preview Handler on Windows, Sushi on Linux).
- `luca --wait <path>`, so another tool knows when the document was closed.
- A direct handoff protocol with VERA (deep link or RPC), only if needed;
  today the native integration edits a local draft and its sibling manifest.
- In block editing: where the cursor lands when a block is selected, and
  whether Enter at the end of a paragraph creates a new block or a line break
  inside the same one.

## Changelog

Luca follows [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html).
The compatibility contract and release rules are in
[CONTRIBUTING.md](CONTRIBUTING.md#versioning). Versions below 1.0.0 are provisional.

- **0.9.2:** native VERA draft editing, detected from a sibling version-1
  `manifest.json` for `page_markdown`, regardless of the file extension. Preview
  page and block properties and the ordered tree with VERA-style threading.
  Edit literal source without automatic list or indentation rewrites; preserve
  unknown syntax, mixed line endings and the positional relationship to stable
  block IDs. Saving only updates the local draft; acceptance and new identities
  remain in VERA. Save As creates an unlinked copy. Compatibility tests run
  against VERA PR #295's acceptance planner, including new parent and child blocks.
  Keep HTML containers intact across blank lines, including centred content.
  Local file links now open in another tab of the same window, preserving the
  caller's view mode. Accept document pills dropped into existing windows,
  reduce the gap above the toolbar, and update the repository documentation.
  Accept Windows line endings in the test harness. Versions 0.9.0 and 0.9.1
  were not published: 0.9.0 failed a Windows test; 0.9.1 was cancelled to
  include these corrections.
- **0.8.0:** open local Markdown, Wikitext and text links from the preview in
  another Luca window, inheriting split or rendered mode. Already-open files
  reuse their window and preserve unsaved changes. Document navigation uses
  wrapping pills with close buttons, keeping the editor centred within the
  window. PDF export suggests the current document's name with a `.pdf`
  extension. Add the terminal command from the Luca menu.
- **0.7.11:** closing any window confirms unsaved tabs; menu and tab-transfer
  events reach the intended window. Launching with a file restores the previous
  session before opening it, preserving drafts. Fix automatic format detection
  after Save As and include plain-text tabs in diagnostics. Consolidate English
  documentation and Linux metadata, remove Flatpak packaging, document SemVer
  and invite installation feedback in releases. Accept Windows line endings
  in the version check. Versions 0.7.9 and 0.7.10 were not published: the first
  failed the Windows version check; the second was cancelled for repository
  cleanup before publication.
- **0.7.8:** **Check for Updates…** in the Luca menu downloads and installs the
  new version, verified with the updater signature, on macOS, Windows and Linux
  (AppImage, `.deb` and `.rpm`). `.mw` is recognised as Wikitext. The table
  editor's texts move into the es/en catalogue.
- **0.7.7:** opens and saves plain text (`.txt`) without imposing markup, a
  formatting bar or an outline; registers Luca as an alternative editor for
  those files. Installers are published as drafts with keyless Sigstore
  signatures, provenance attestations and hash checks.
- **0.7.6:** editor and preview scroll in step in both directions; the preview
  only rebuilds changed blocks and an edited diagram stays visible until the
  new one is ready; less work per keystroke (session, outline and text copy).
- **0.7.5:** footnotes (`⌘⌥F`), shortcut help grouped in Preferences, restored
  drafts that detect external edits, and Mermaid in strict mode.
- **0.7.4:** double-clicking in the Finder opens the right file, session
  restore becomes optional and on macOS all documents can be closed without
  quitting.
- **0.7.3:** restores the macOS build (ad-hoc signature) and the wiki preview
  follows the light or dark theme.
- **0.7.1:** Spanish and English interface, named designs, wiki CSS and
  installing the `luca` command from Preferences.
- **0.6.1:** rescue of 0.6.0: a CSP that blocked CodeMirror's styles,
  confirmations that did not block, byte-faithful CRLF saving, toolbar and
  tables per format, recent files in the File menu and the outline as a side
  panel.
- **0.6.0:** per-document Markdown and Wikitext editing; sanitised MediaWiki
  preview; palette, help, search, outline, recovery and recent files; tabs
  across windows; settings migration, exportable diagnostics and narrower
  network and file permissions. Withdrawn: do not use.
- **0.5.0:** single instance, multiple opening and CLI; reorderable tabs;
  multiple selections; block editing in split view too; web links in the
  default browser; public identity and updated installers.
- **0.4.2:** local Source Serif 4 and Fira Code fonts.
- **0.4.1:** tab fixes and presentation improvements.

## About Luca

Named after Luca Pacioli, who studied the geometric construction of letters in
*Divina proportione* (1509). The icon is his «L».

Luca is a [MediaFranca](https://mediafranca.net) initiative, created by
[Herbert Spencer González](https://github.com/hspencer). It was designed as the
native external editor for [Vera](https://github.com/mediafranca/vera), but
does not depend on it: Vera hands over a file, Luca edits and saves it as it
is. Its provenance and work record are also documented in
[Casiopea](https://wiki.ead.pucv.cl/Luca).

## Licence

Luca is an initiative of [MediaFranca](https://mediafranca.net), released as
free software under the [European Union Public Licence 1.2](LICENSE) for software sovereignty.

<div align="center">

<img src="assets/raised-fist.svg" width="56" alt="Raised fist"><br>
<sub>Raised fist: Eugenio Hansen, OFS,
<a href="https://creativecommons.org/licenses/by-sa/4.0/">CC BY-SA 4.0</a>, via
<a href="https://commons.wikimedia.org/w/index.php?curid=65787095">Wikimedia Commons</a>.</sub>
<p>
<a href="https://github.com/mediafranca/luca/releases/latest"><img src="https://img.shields.io/github/v/release/mediafranca/luca?style=flat" alt="Latest release"></a>
<a href="https://github.com/mediafranca/luca/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/mediafranca/luca/release.yml?style=flat&amp;label=release" alt="Release workflow"></a>
<a href="LICENSE"><img src="https://img.shields.io/badge/licence-EUPL%201.2-blue?style=flat" alt="Licence: EUPL 1.2"></a>
<a href="https://github.com/mediafranca/luca/releases/latest"><img src="https://img.shields.io/badge/platforms-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-555?style=flat" alt="Platforms: macOS, Windows and Linux"></a>
</p>
</div>
