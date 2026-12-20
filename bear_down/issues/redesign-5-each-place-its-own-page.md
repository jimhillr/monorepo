---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Redesign"
order: 40
added: 2026-12-20
---

Schedule, Watch and How it works are views the app draws (`?view=schedule`, `?view=watch`, `?view=how`), so before the app runs, and with JavaScript off, each shows the prerendered rooting guide and then swaps ([decision 0021](../docs/decisions/0021-one-menu-and-a-place-for-everything.md), downsides). Have `bear_down page --site` write a page for each (`schedule.html`, `watch.html`, `how-it-works.html`, served at `/schedule`, `/watch` and `/how-it-works`) with that place prerendered in the app's markup, point `bear_down_core::nav` at the new addresses, keep the old `?view=` links working, add the pages to `sitemap.xml` and `llms.txt`, and extend `tests/prerender.spec.ts` to each. This closes [week-ahead-in-prerender](week-ahead-in-prerender.md) and [record-in-prerender](record-in-prerender.md); do them together.
