---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Prediction model
order: 60
added: 2026-12-05
---

docs/elo-tuning.md tuned K, home field and the season regression on games one week ahead, but since the betting line covers this week and next, Elo is only used for games two or more weeks ahead and for the playoffs, where frozen ratings keep only about 90% (2 weeks) to 67% (12 weeks) of their gap ([the prediction model plan](../docs/plans/2026-12-prediction-model.md), findings 1 and 3). Retune `EloParams` with `bear_down backtest` (../docs/model-scorecard.md) against the scores that matter now: games two or more weeks ahead and season-level playoff odds, tuned on one block of seasons and checked on the next. Update elo-tuning.md and the guard test `tuned_defaults_beat_the_starting_values_on_recent_seasons`. Do it after simulate-team-strength-uncertainty, which changes what the best values are.
