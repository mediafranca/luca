# Performance baseline

Reproducible measurement of the development tree on 21 October 2026, before
optimising how the preview loads:

These are historical figures, not measurements of the current release or its
VERA preview. The native timing and memory matrix below is still pending.

| Distributed resource | Uncompressed size |
| --- | ---: |
| all of `ui/` | 15.4 MB |
| `ui/vendor/` | 13.4 MB |
| Mermaid | 5.4 MB |
| ELK | 2.5 MB |
| ZenUML | 3.3 MB |
| tidy-tree | 12 kB |
| previous interface icon (1024 px) | 1.29 MB |
| current interface icon (512 px) | 312 kB |

Values come from `du -sb` and `find -printf %s`; they measure bytes of the
installed tree, not the compressed installer size. `node_modules/` and
`src-tauri/target/` are not part of the distributed application.

Marked and Mermaid are imported the first time a view with a preview is
entered. ELK, tidy-tree and ZenUML are only imported if the document mentions
them. Each document versions its render and discards stale results.

All three engines stay in every package: making them downloadable would break
the offline contract and add a second network policy. Lazy loading avoids
their start-up cost without making the same document depend on the machine it
is opened on. Revisit this if installer or memory measurements show a larger
benefit than that cost.

## Pending manual matrix

Start-up time, memory with 1/10/50 tabs and typing latency need a native build
and system tools. To compare versions, use the same machine, a release build
and fixed-size documents; record the median of five start-ups, stable memory
after 30 seconds and the 50th/95th percentiles of typing latency. No figure
obtained in a browser is published, because it represents neither the WebView
nor the Rust process.
