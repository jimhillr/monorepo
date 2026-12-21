---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Redesign"
order: 40
added: 2026-12-20
---

Watch and How it works are views the app draws (`?view=watch`, `?view=how`), so before the app runs, and with JavaScript off, each shows the prerendered rooting guide and then swaps ([decision 0021](../docs/decisions/0021-one-menu-and-a-place-for-everything.md), downsides). Schedule is done (2026-12-21): `bear_down page --site` writes `schedule.html` (`cli/src/week_page.rs`), `bear_down_core::nav` gives it the path `/schedule` (`Place::path`, `Place::from_view` keeps `?view=schedule` working), and the app reads its place from the path (`web/src/view.rs`, `from_address`). Do the same for the other two: `watch.html` at `/watch` and `how-it-works.html` at `/how-it-works`, each with that place prerendered in the app's markup and its own stylesheet linked if it has one, add them to `sitemap.xml` and `llms.txt`, and add a `@smoke` case to `tests/prerender.spec.ts` for each. How it works closes [record-in-prerender](record-in-prerender.md) (`bear_down page` then needs `--record`, and the deploy must write `record.json` before it); do them together.
