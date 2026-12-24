---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

The section pages are missing what the guide already has: /standings, /injuries, /stats, /stats/<team>, /help and /money have no `<link rel="canonical">` (WEB-103), no Open Graph tags (WEB-108) and no JSON-LD (WEB-205), and `sitemap.xml` (`sitemap()` in `cli/src/page.rs`) leaves out /help and the 32 /stats/<team> pages (WEB-105) although `llms.txt` links them. Add the head tags once, in `page()` in `cli/src/chrome.rs`, which writes all of these pages, and list every public page in the sitemap, with a test that every HTML file the release writes is in it. Also use one `lang` everywhere: the app's pages (`web/index.html`) and 404 say `en`, the static pages `en-US` (spelling.md asks for `en-US`). Found by the [2026-12-19 live-ux audit](../docs/audits/2026-12-19-bear_down-live-ux.md).
