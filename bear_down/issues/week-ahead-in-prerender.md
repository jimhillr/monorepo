---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Real time / Phase 6: Nothing else to open"
order: 85
added: 2026-12-14
---

The week ahead (BEAR-018, `web/src/week_ahead.rs`) is drawn only by the app, so `?view=schedule` with JavaScript off, and agents reading the HTML, see no week ahead (WEB-201 in [web.md](../../standards/docs/web.md)). Write it into a prerendered schedule page from `bear_down page` (`cli/src/page.rs`) once the load-flicker work (PR 1551) has landed, in the app's markup, with a prerender test. Done when the schedule view's HTML lists the week's games before the app runs.
