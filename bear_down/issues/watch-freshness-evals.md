---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Cheapest way to watch / Phase 4: Freshness"
order: 40
added: 2026-12-05
---

Evals in [evals.toml](../evals.toml) that fail when any offer in `data/watch/services.toml` was checked over 45 days ago during the season, or a scheduled game has no outlet. Add (Jim signed off ESPN's scoreboard JSON as a cross-check only, 2026-12-05) a nightly cross-check that fails when a game's network differs from `data/broadcasts/<season>.toml`. [Plan](../docs/plans/2026-12-cheapest-way-to-watch.md).
