---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Prediction model
order: 47
added: 2026-12-13
---

Nothing says when a live build goes unrecorded: the [Bear Down record workflow](../../.github/workflows/bear-down-record.yml) runs after deploys through `workflow_run`, which the repo-health badges don't cover. Add a cd eval in [evals.toml](../evals.toml) that fails in season when the newest build in `record.json` (add a `latest` field beside `started`) is more than 30 hours older than the live guide's `generated_at`, and split the game table by `odds_source` (line or Elo) once a season has enough Elo-only games to show, since the backtest scores them very differently ([scorecard](../docs/model-scorecard.md)).
