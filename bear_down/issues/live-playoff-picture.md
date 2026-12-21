---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Real time / Phase 4: The live picture"
order: 51
added: 2026-12-21
---

Show the playoff picture if the scores hold ("as it stands, the Bears are the 3 seed"), from the [plan](../docs/plans/2026-12-real-time.md)'s estimate loop: run `bear_down_core`'s standings and tiebreakers in the page with each game in progress counted as its current leader winning (a tie as a tie). Check the wasm bundle stays inside the page's size budget (WEB-3xx in [standards/docs/web.md](../../standards/docs/web.md)) before and after; if the standings code pushes it over, load it only while games are on. Labeled an estimate with its age. Can be built beside [live-odds-estimate](live-odds-estimate.md).
