# Dependencies and licences

Luca is distributed under the EUPL 1.2. It also incorporates third-party
dependencies with their own licences. The full notices shipped with each
package are kept in the distributions built from `node_modules` and Cargo.

## VERA compatibility tests

`tests/fixtures/vera/external-editing-166b150c.ts` is an unmodified test-only
snapshot from [VERA](https://github.com/mediafranca/vera), licensed under
AGPL-3.0. Its licence is included alongside the fixture. This acceptance planner
is not included in Luca's application bundle; it verifies round-trip
compatibility with VERA PR #295. Luca's runtime only edits the local draft.

## Wikitext highlighting

`@bhsd/codemirror-wikitext` adapts the Wikitext mode of MediaWiki's CodeMirror
extension for standalone use with CodeMirror 6. Both are published under
**GPL-2.0-or-later**. Their source code and licence are at:

- <https://github.com/bhsd-harry/codemirror-mediawiki/tree/wikitext>
- <https://github.com/wikimedia/mediawiki-extensions-CodeMirror>

Luca only uses the local highlighting grammar; it does not enable the
extensions that rely on a CDN, remote linting or web navigation.

The `npm audit --omit=dev` review of `0.12.1` (21 October 2026) reports
high-severity transitive advisories in `braces`, inside the lint tooling that
ships with the package. That tooling does not reach `ui/`; the build only
imports `mediawikiLanguage`. No fix is published short of replacing the
dependency, so the advisory is reviewed on every release.

## Mermaid and KaTeX

The same audit reports a low-severity prototype-pollution advisory in KaTeX, a
transitive dependency of the ELK adapter. npm's suggested fix downgrades
`@mermaid-js/layout-elk` to an incompatible version and is not applied
automatically. Luca configures Mermaid in strict mode with sanitised content
and no active HTML, and keeps the advisory open until the compatible chain
publishes an update.

## Rust and system dependencies

The `cargo-audit 0.22.2` review of `Cargo.lock` (21 October 2026) finds no
known vulnerabilities. It records six transitive warnings:

- `proc-macro-error` is unmaintained and arrives through the GTK 3 family;
- `zbus_names`, `zvariant` and `zvariant_derive` are unmaintained and arrive
  through `zbus`, used by the opener and single-instance plugins;
- `glib 0.18.5`, part of GTK/WebKit on Linux, carries the soundness advisory
  RUSTSEC-2024-0429;
- `tokio 1.54.0`, used by Tauri and reqwest, was yanked from the index.

None of them are direct dependencies that can be replaced without changing
Tauri or its plugins. The CI matrix builds against the lockfile, and this
audit should be repeated on every release. Luca's direct Rust dependencies use
compatible permissive licences (MIT, Apache-2.0 or both); `objc2`, used only
for printing on macOS, is MIT.

Tauri provides the runtime and the local protocol. Its plugins cover dialogs,
external links, the single instance and signed updates. reqwest is used only
for the HTTPS MediaWiki preview, and serde/serde_json model its responses and
the diagnostics report. The size baseline is in
[`docs/performance.md`](docs/performance.md).
