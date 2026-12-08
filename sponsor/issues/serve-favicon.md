---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Serve sponsor's favicon from the Worker: embed the generated `docs/favicon.svg` (and an ICO and 180 pixel apple-touch PNG listed as `[[output]]` in [docs/favicon.toml](../docs/favicon.toml)) with `include_bytes!`, answer `/favicon.svg`, `/favicon.ico` and `/apple-touch-icon.png` with long cache headers, and add the two icon links to the page head in `src/pages.rs`. The system is in [favicons.md](../../design_system/docs/favicons.md).
