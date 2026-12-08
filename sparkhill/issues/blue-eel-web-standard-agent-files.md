---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Blue Eel is a public site under [web.md](../../standards/docs/web.md) but meets none of its search and agent rules: no `robots.txt`, `sitemap.xml` or `llms.txt` (WEB-105, WEB-202, WEB-206), no canonical link or Open Graph tags (WEB-103, WEB-108), no `SoftwareApplication` JSON-LD (WEB-205). Since 2026-12-08 `index.html` paints a static copy of the header and the first page before the wasm runs (WEB-306), but it is a hand copy shown to browsers only while the app loads, not a prerender of every route (WEB-201). Prerender the pages and generate the files at build time. The sparkhill website has its own issue ([website-web-standard-agent-files.md](website-web-standard-agent-files.md)); the canonical host follows the jimhillr.com move. Found by the blueeel live-ux audit: [report](../docs/audits/2026-11-29-blueeel-live-ux.md).
