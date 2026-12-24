---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

The canonical link stays on the first page opened: `WebNavbar` in [main.rs](../src/main.rs) passes the route's address to `document::Link`, which Dioxus 0.7 never updates after the first render, so moving from Home to History still names Home (WEB-103 in [web.md](../../../standards/docs/web.md)). A page opened directly is right. Set it straight on the document beside the title in [page_head.rs](../src/page_head.rs), and check it after a click in [page-titles.spec.ts](../tests/page-titles.spec.ts).
