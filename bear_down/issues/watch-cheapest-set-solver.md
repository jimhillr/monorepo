---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Cheapest way to watch / Phase 2: Solver"
order: 20
added: 2026-12-05
---

Exact minimum-cost cover in `bear_down_core`: 30-day passes starting on any game day and season passes, DP over uncovered games branching on the earliest one, ties to fewer subscriptions. Tests on hand-checked seasons and a property test against a greedy cover. The CLI writes a `watch` section for every team and both answers (in market or not; no antenna is assumed, Jim 2026-12-05) and documents it in [rooting-json.md](../docs/rooting-json.md). [Plan](../docs/plans/2026-12-cheapest-way-to-watch.md).
