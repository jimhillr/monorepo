---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Blue Eel now has `robots.txt`, `sitemap.xml` and `llms.txt` (WEB-105, WEB-202, WEB-206), a canonical link and Open Graph tags per route (WEB-103, WEB-108) and `SoftwareApplication` JSON-LD (WEB-205), all written at release by `blue_eel_cloudflare/src/site.rs`. Left: WEB-201. Since 2026-12-08 `index.html` paints a static copy of the header and the first page before the wasm runs (WEB-306), but it is a hand copy, not a prerender of every route, and each route's title and description are set only by the app at runtime (WEB-101). Prerender each route's page, title and description at build time (with Dioxus 0.7's static generation once [webapp-dioxus-0-7-for-design-system](webapp-dioxus-0-7-for-design-system.md) lands), and add a `cd` eval that the deployed `robots.txt`, `sitemap.xml` and `llms.txt` answer 200. Change `site::ORIGIN` when the app moves to jimhillr.com. Found by the blueeel live-ux audit: [report](../docs/audits/2026-11-29-blueeel-live-ux.md).
