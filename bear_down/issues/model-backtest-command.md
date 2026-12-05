---
kind: todo
priority: priority
tags: [agent-generated]
epic: Prediction model
order: 10
added: 2026-12-05
---

Add a `bear_down backtest` command (in `cli`, scoring code in `core`) that reproduces the tables in [the prediction model plan](../docs/plans/2026-12-prediction-model.md) from `core/fixtures/seasons.csv`: per-game Brier score, log loss, calibration slope and reliability bins for Elo and for the betting line; the same for Elo frozen 0 to 16 weeks ahead; and season-level playoff and Super Bowl odds for every team and week of 2005 to 2025 via `Schedule::as_of` and `simulate`. Write the results to `docs/model-scorecard.md` (generated, with the command and date in it). Add `cargo` evals that fail when the playoff-odds Brier score or calibration slope gets worse than the committed values by more than the run-to-run noise, at a simulation count small enough for CI (the scratch run took about 1 minute at 4,000 seasons with this week's games skipped). Done when the plan's numbers can be regenerated with one command and elo-tuning.md points to it.
