# Privacy and connectivity

Luca works with local files first. Text, recovery drafts, preferences and the
list of recent files stay on the device. Luca has no telemetry, no accounts and
sends no documents to MediaFranca.

## When it uses the network

- The Markdown and Mermaid renderers, the fonts and the interface resources ship
  with the application and work offline. There is no CDN fallback. Images with
  explicit HTTPS URLs can still contact their hosts when displayed; use local
  media for an offline document.
- The Wikitext preview sends document content over the network. When
  it runs, Luca sends the text and a context title over HTTPS to the MediaWiki
  API chosen in Preferences. The interface shows the wiki, and whether the
  preview is updating, current, cached or failed. Source editing stays
  available offline.
- Every wiki request goes through a single path that requires HTTPS without
  credentials in the URL, limits time (15 s), size (5 MiB) and redirects (3),
  and sends no cookies or browser sessions.
- **Check for Updates…** contacts GitHub only when you choose it. It downloads
  the release manifest and, if you accept, the installer, which is installed
  only if it carries a valid signature from Luca's updater key.
- Web links open explicitly in the default browser. Links to supported local
  documents open in Luca, without uploading those files.
- Native VERA editing reads the local source and sibling `manifest.json`.
  Saving updates only the working source. Luca makes no requests to VERA and
  never writes into its graph; acceptance is a separate action in VERA.
- Relative media are authorised one by one and only for known media
  extensions; the local protocol exposes no global scope. The CSP keeps
  `style-src 'unsafe-inline'` because the interface and the design tokens
  generate local styles, not to admit document content.

The configured wiki may log requests under its own policy. For content that
must not leave the device, use source mode or a wiki under your control.

## Diagnostics

**Preferences ▸ Export Diagnostics…** creates a JSON file you can review before
sharing. It includes version, platform, settings schema, capabilities and tab
counts by state and format. It does not include text, file names or paths,
recent files, the wiki URL, cookies, credentials or design tokens.

## Local data and recovery

The WebView keeps preferences, formats associated with paths, recent files and
a recovery snapshot for documents with changes. Recovery creates an unsaved
tab and never replaces the original file automatically. To remove this data,
uninstall Luca and delete its application data with the system's tools. Its
location depends on macOS, Windows or Linux and on the WebView; saved documents
are not removed with it.

Settings migrations carry a schema version, are incremental and keep unknown
keys. Before going back to an older version, export your designs from
Preferences.
