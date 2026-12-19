---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Every page's title is "CahokiaCahokia": dx writes Dioxus.toml's title into index.html's <title>, which already says Cahokia, and the app never sets a per-page title. No page has a meta description. Remove the duplicate (keep the title in one place), give each route its own document::Title ("Family Tree · Cahokia" and so on) and a meta description, and assert both in a Playwright test (WEB-101 in [web.md](../../../standards/docs/web.md)). Found by the [live UX audit](../../docs/audits/2026-12-19-cahokia-live-ux.md).
