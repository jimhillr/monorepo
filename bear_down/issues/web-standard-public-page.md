---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Make the public page meet [web.md](../../standards/docs/web.md) (rollout step 4 for bear_down): the HTML the server sends has an empty body, so with JavaScript off, and on a phone until the 2 MB wasm runs, a fan sees nothing (WEB-201, WEB-306). Prerender the guide at build time from `rooting.json` (header, the Bears' odds and the ranked games as text) and hydrate on top; add a generated `robots.txt`, `sitemap.xml` and `llms.txt` (WEB-105, WEB-202, WEB-206), `SoftwareApplication` or `WebSite` JSON-LD (WEB-205), and a `404.html` so unknown paths return 404 instead of Pages' single-page-app fallback (WEB-106). Found by the [live-ux audit](../docs/audits/2026-11-29-bear_down-live-ux.md).
