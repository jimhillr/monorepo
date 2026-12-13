---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Prediction model
order: 47
added: 2026-12-13
---

Nothing says when a live build goes unrecorded: the live Worker's `Recorder` Durable Object only logs a failed look at the site (`live/src/glue/recorder.rs`), and no eval watches it; nor does any eval fail when the deploy couldn't read the record from D1 (`record.json` then has an `error`). Add a cd eval in [evals.toml](../evals.toml) that fails in season when the newest build in `record.json` (add a `latest` field beside `started`) is more than 30 hours older than the live guide's `generated_at`, and split the game table by `odds_source` (line or Elo) once a season has enough Elo-only games to show, since the backtest scores them very differently ([scorecard](../docs/model-scorecard.md)).
