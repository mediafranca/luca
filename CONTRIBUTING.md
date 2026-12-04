# Contributing to Luca

Thanks for your interest in Luca, the Markdown and Wikitext editor of the
MediaFranca ecosystem and external editor for
[Vera](https://github.com/mediafranca/vera). Contributions of code,
documentation, bug reports or ideas are welcome.

Repository documentation is kept in English. The living Spanish documentation
is at [vera.mediafranca.net/luca](https://vera.mediafranca.net/luca/).

## Development environment

You need [Rust](https://rustup.rs), the Tauri 2 CLI, Node.js 22 (used by CI)
and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for
your system. Install the CLI with `cargo install tauri-cli --version '^2'`.

```bash
git clone https://github.com/mediafranca/luca
cd luca
npm ci               # use the committed dependency versions
cargo tauri dev      # runs the app; 'npm run vendor' runs first (beforeDevCommand)
```

To package the native app for the current system:

```bash
cargo tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

This local override skips updater signatures; ordinary `cargo tauri build`
requires `TAURI_SIGNING_PRIVATE_KEY`. Release CI holds that private key and
produces the signed update artifacts. Do not add it to source control.

## Layout

- `ui/`: frontend (HTML/CSS/JS). The editor is CodeMirror; its bundle source is
  `ui/editor.src.js`, bundled by esbuild into `ui/vendor/`.
- `src-tauri/`: native shell (Rust + Tauri).
- `specs/`: [Allium](https://github.com/mediafranca) specification of the
  behaviour.
- `scripts/vendor.mjs`: copies the local preview engines and bundles
  CodeMirror with the Markdown and Wikitext modes.

`ui/vendor/` and `node_modules/` are not versioned: `npm run vendor`
regenerates them. The [README](README.md#source-map) has a full source map.

## Spec first

Luca's behaviour lives in `specs/*.allium`. If your change alters what Luca
does (not only how), **update the spec** and validate it:

```bash
allium check specs/
```

Respect the contract with Vera that the spec records: Luca saves Markdown and
Wikitext as they are (no injected metadata), preserves syntax it does not
understand, never deletes the file, and a new opening never closes the ones
already open.

For VERA drafts, preserve the sibling manifest and literal source, including
unknown syntax and the positional relationship to `stableBlockIds`. Luca never
accepts edits into the graph. The pinned upstream grammar and acceptance
planner are documented in [the VERA fixture](tests/fixtures/vera/README.md).

## Verification

Before proposing a change, run what matches its scope:

```bash
npm test
npm run vendor             # always rebuilds ui/vendor/ from current sources
cargo fmt --check --manifest-path src-tauri/Cargo.toml
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
allium check specs/
```

Native tests need the system's Tauri/WebKit dependencies. Interface and
integration changes must also be checked by hand in Tauri: a browser review
does not cover dialogs, menus, files or system associations.

## Style

- Small, focused changes; prefer the simplest solution that works.
- No new dependencies for what a few lines can do.
- Leave the user's file untouched: no silent normalisation on save.
- Every interface string goes through `ui/i18n.js`, in Spanish (the source
  catalogue) and English.

## Pull requests

1. Branch from `main`.
2. Describe the *what* and the *why*; link the issue if there is one.
3. Run the checks above and describe any manual or platform validation still
   pending.

## Licence of contributions

By contributing you agree that your work is published under the **EUPL 1.2**,
the project's licence (see [LICENSE](LICENSE)).

## Distribution

See [docs/distribution.md](docs/distribution.md) for releases, the updater
signature and the Homebrew cask.

## Versioning

Luca follows [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html).
Its public compatibility contract covers the documented CLI, file associations,
document formats and preservation guarantees, and exported design JSON. Internal
Tauri commands and UI implementation details are private.

Before 1.0.0, the interface is provisional: use a minor release for new features
or incompatible changes, and a patch for compatible fixes. From 1.0.0, use a
major release for incompatible changes, a minor for compatible additions or
deprecations, and a patch for compatible fixes. A minor or major bump resets
the lower numbers to zero. Documentation alone does not require an app release.

Published versions and tags are immutable. Ship corrections under a new version;
never replace an existing release's binaries. Use `-alpha.N`, `-beta.N` or
`-rc.N` for prereleases and mark them as prereleases on GitHub. Before tagging,
update the version files and changelog listed in the distribution guide.
