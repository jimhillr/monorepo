---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Prediction model
order: 85
added: 2026-12-14
---

Late in the season the Super Bowl odds are too sure: calibration slope 0.77 in weeks 13 to 15 and 0.80 in weeks 16 to 18 ([model-scorecard.md](../docs/model-scorecard.md#winning-the-super-bowl)); teams given 30% or more won 2 of 23 times. A bye rest bonus (adopted 2026-12-14) and a smaller playoff rating gap did not fix it ([elo-tuning.md](../docs/elo-tuning.md#playoff-games)): the gap scale helped the Brier score on both halves but hurt log loss on the later one, and the earlier and later seasons disagree (slope 0.62 against 1.12). Only 21 champions are scored, so first measure how much of the miss is noise (bootstrap the seasons), then try a rating spread that grows with weeks ahead into January, and adopt only what wins on both halves.
