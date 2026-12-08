---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Cheapest way to watch / Phase 2: Solver"
order: 25
added: 2026-12-06
---

The solver reports only the cheapest plan. The plan also asks for the next cheapest plan when it is within $10, so a fan can choose convenience (one live-TV service instead of three streamers, say), and for ties broken by fewer services after fewer subscriptions; `bear_down_core::watch::cheapest` breaks ties by fewer subscriptions, then the offer listed first. Add both to the solver and a `runner_up` plan to the `watch` section in [rooting-json.md](../docs/rooting-json.md). [Plan](../docs/plans/2026-12-cheapest-way-to-watch.md).
