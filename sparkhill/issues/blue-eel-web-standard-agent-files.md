---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Blue Eel is a public site under [web.md](../../standards/docs/web.md) but meets none of its search and agent rules: no `robots.txt`, `sitemap.xml` or `llms.txt` (WEB-105, WEB-202, WEB-206), no canonical link or Open Graph tags (WEB-103, WEB-108), no `SoftwareApplication` JSON-LD (WEB-205), and an empty `<body>` until the wasm runs, so crawlers, agents and slow phones see a blank page (WEB-201, WEB-306). Prerender the home page (or at least its header, title, tagline and Begin link inline in `index.html`) and generate the files at build time. The sparkhill website has its own issue ([website-web-standard-agent-files.md](website-web-standard-agent-files.md)); the canonical host follows the jimhillr.com move. Found by the blueeel live-ux audit: [report](../docs/audits/2026-11-29-blueeel-live-ux.md).
