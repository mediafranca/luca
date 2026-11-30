# Distributing Luca

## Releases

Follow the [versioning policy](../CONTRIBUTING.md#versioning). Published versions,
tags and binaries must not be replaced. A tag must be `v` followed by the exact
version in the source tree.

Pushing a `vX.Y.Z` tag runs `.github/workflows/release.yml`. It builds the
installers for macOS (universal DMG and updater `.app.tar.gz`), Windows (`.msi`
and NSIS `-setup.exe`) and Linux (`.AppImage`, `.deb` and `.rpm`) and publishes
them as a draft release that only goes public once every platform is green.

Each release carries:

- `checksums-*.txt` with the size and SHA-256 of every installer, produced by
  `scripts/artifact-manifest.mjs`;
- a keyless Sigstore bundle (`.sigstore.json`) per installer and a GitHub
  provenance attestation;
- `.sig` files and `latest.json`, the manifest the in-app updater reads. They
  are signed with the updater key held in the `TAURI_SIGNING_PRIVATE_KEY`
  repository secret; the public half is in `src-tauri/tauri.conf.json`.

The version lives in six files (`package.json`, `package-lock.json`,
`src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`
and the changelog in `README.md`). Bump them together before tagging.

## Homebrew (macOS)

`Casks/luca.rb` installs the universal DMG and links the `luca` command. Its
SHA-256 comes from the release's `checksums-macOS-*.txt`. It is declared
`auto_updates` because Luca updates itself. The cask is prepared for a tap of
its own and has not been tested on macOS yet.

The repository can be added as a tap through its explicit URL:

```sh
brew tap mediafranca/luca https://github.com/mediafranca/luca.git
brew install --cask mediafranca/luca/luca
```

Before announcing it, on a Mac:

```sh
brew style --cask mediafranca/luca/luca
brew audit --cask mediafranca/luca/luca
brew install --cask mediafranca/luca/luca
luca --version
```

Also check that the app opens and that files open from the Finder. Homebrew
applies quarantine; see the README for how to remove it. The cask does not
strip attributes in an install script and does not claim to be accepted in
`homebrew/cask`.

After each release, download its `checksums-*.txt`, verify the files and
update the cask's `version` and `sha256`. Never point it at a release that does
not exist yet.

## Sources

- [Cask Cookbook](https://docs.brew.sh/Cask-Cookbook)
- [Homebrew security](https://docs.brew.sh/Homebrew-Security-and-Supply-Chain)
- [Tauri updater](https://v2.tauri.app/plugin/updater/)
