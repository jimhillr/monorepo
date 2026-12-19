---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

The first HTML is an empty <div id="main"> with no styles, so the page is blank until the 980 KB (gzip) wasm downloads and runs; on a slow phone connection that is several seconds of white screen. Prerender the pages (the Blue Eel and Bear Down prerender pattern) or at least put the header and a styled loading state in index.html, and preload the wasm and main font (WEB-306 and WEB-201 in [web.md](../../../standards/docs/web.md)). Found by the [live UX audit](../../docs/audits/2026-12-19-cahokia-live-ux.md).
