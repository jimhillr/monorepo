---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Prediction model
order: 80
added: 2026-12-05
---

Simulated playoff games use plain Elo with home field: no credit for a bye week's rest, and Super Bowl odds late in the season are still overconfident (calibration slope about 0.7 in weeks 13 to 18; in 243 real playoff games Elo scored 0.2256 against the line's 0.2216) ([the prediction model plan](../docs/plans/2026-12-prediction-model.md), finding 3). With `bear_down backtest` (../docs/model-scorecard.md), test a rest bonus for the bye team in the divisional round and a smaller rating gap in playoff games, on held-out seasons, and adopt what wins. Lowest of the model issues: few games, small gain.
