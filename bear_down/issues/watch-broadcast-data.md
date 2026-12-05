---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Cheapest way to watch / Phase 1: Broadcast data"
order: 10
added: 2026-12-05
---

Add `Outlet` and `Reach` to `bear_down_core`, the Sunday afternoon rule (CBS when the road team is AFC, FOX when NFC, from the `gametime` and `weekday` that [#1146](https://github.com/jimhillr/monorepo/pull/1146) adds), `bear_down/data/broadcasts/2026.toml` for every other remaining 2026 game, `bear_down/data/watch/services.toml` with each offer's price checked against the vendor's own page, and `bear_down/data/watch/markets.toml` with each team's home TV market in plain words and a dated source. Unit tests; no visible change. [Plan](../docs/plans/2026-12-cheapest-way-to-watch.md), BEAR-013.
