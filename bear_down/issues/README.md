# Notes on bear_down's issues

Build v1 in this order: priority issues first, then the backlog. Each issue
links the decision that explains it.

## Prediction model

Goal: odds and picks a fan can trust, checked against past seasons and
shown on the page. Plan and findings:
[docs/plans/2026-12-prediction-model.md](../docs/plans/2026-12-prediction-model.md).
Judge each one with `bear_down backtest` and the
[model scorecard](../docs/model-scorecard.md) it writes.
`simulate-team-strength-uncertainty` changes decision 0003 and needs Jim's
approval of its decision record.

## Cheapest way to watch

Goal: BEAR-013, the least a fan pays to watch every remaining game at
home, per team, home market and antenna. The design is in
[the plan](../docs/plans/2026-12-cheapest-way-to-watch.md). Phase 1 needs
the kickoff times from #1146 on `main`; each phase needs the one before.
