---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Prediction model
order: 30
added: 2026-12-05
---

`spread_win_probability` in `core/src/sim.rs` turns a betting line into a win chance as Φ(spread / 13.45), which is not sure enough: favorites it calls 77% won 82% over 2005 to 2025 (calibration slope 1.21), and a divisor of 11 to 12 scores better on both 2005 to 2018 and 2019 to 2025 ([the prediction model plan](../docs/plans/2026-12-prediction-model.md), finding 2). Read nflverse's `home_moneyline` and `away_moneyline` columns in `core/src/games.rs` (add them to `fixtures/seasons.csv`), use the moneyline with the bookmaker's margin removed when a game has one, and otherwise a spread curve refitted out of sample. Score both with `bear_down backtest` (../docs/model-scorecard.md), update decision 0004 with an amendment and docs/elo-tuning.md's 'Against betting lines', and keep `odds_source` as `line`. Done when the line's calibration slope on held-out seasons is within 0.05 of 1.
