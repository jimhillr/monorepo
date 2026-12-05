---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Prediction model
order: 70
added: 2026-12-05
---

Elo ignores what the betting line just told us: a team whose quarterback is out gets the line for two weeks and then snaps back to its old Elo rating for every later simulated game ([the prediction model plan](../docs/plans/2026-12-prediction-model.md), finding 3). Try carrying part of the gap between the line-implied rating difference and the Elo difference into both teams' ratings for later games (and decaying it), score it with `bear_down backtest` (../docs/model-scorecard.md) on games two or more weeks ahead and on playoff odds, and adopt it only if it wins on held-out seasons. The backtest must use only lines that were available at the time (`Schedule::as_of` keeps this week's and next week's). Record the result in elo-tuning.md either way.
