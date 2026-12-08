---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Serve controlled_chaos's favicon in its web build: add `favicon.svg`, `favicon.ico` and a 180 pixel `apple-touch-icon.png` as `[[output]]` entries in [docs/favicon.toml](../docs/favicon.toml) under `web/`, have `bevy-release.sh web` copy them to the site root and add the icon links to the index.html it writes. Part of [web-standard-page-basics.md](web-standard-page-basics.md); the system is in [favicons.md](../../design_system/docs/favicons.md).
