---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Prediction model
order: 40
added: 2026-12-05
---

The page asks fans to trust odds it never accounts for ([the prediction model plan](../docs/plans/2026-12-prediction-model.md), finding 5). (1) Each nightly build appends what it published to a committed file per season and week (every team's playoff and Super Bowl odds and each game's win chance, with the model version), so past predictions are what we really said, not 'rebuilt with today's model'. (2) Once results are in, score them (Brier score and 'when we said 70% it happened N% of the time') next to the 2005 to 2025 backtest. (3) Add a 'How accurate is this?' section to the page and the user guide: the calibration table, a plain account of what the model uses (betting lines for two weeks, team ratings from results after that) and what it can't see (injuries beyond the line, rest, weather), and why a 70% call still misses three times in ten. Replace 'from 100,000 simulated seasons' as the only trust signal. Propose a requirement under the next free BEAR number (odds are calibrated and the record is shown) in the same PR for Jim's review, with its evals. Needs model-backtest-command first.
