---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

The prerendered `/watch` leaves out the flex notes under the total (`watch-flex` and `watch-flex-cross` in `web/src/watch_view.rs`; `cli/src/places/watch.rs` has neither), so the paragraph that says a game may move to a service the plan lacks is missing with JavaScript off, and it is the page's largest paint: 4.2 s in a mobile Lighthouse run against WEB-303's 2.5 s, for a performance score of 0.83 against 0.90 ([audit 2026-12-23](../docs/audits/2026-12-23-bear_down-live-ux.md), finding 5). Write both notes in the prerender from the same `bear_down_core` words, and compare the two in `tests/prerender.spec.ts` for a team whose plan has them (the sample guide evidently has none). Done when the served `/watch` contains them and its lab LCP is under 2.5 s.
