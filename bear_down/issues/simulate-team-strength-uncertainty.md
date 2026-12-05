---
kind: todo
priority: priority
tags: [agent-generated]
epic: Prediction model
order: 20
added: 2026-12-05
---

Season odds are overconfident (teams given 85% of the playoffs made it 77% of the time, 2005 to 2025) because every simulated season treats today's Elo ratings as exact and fixed. Following [the prediction model plan](../docs/plans/2026-12-prediction-model.md), finding 1: make ratings uncertain inside `simulate` (`core/src/sim.rs`), by updating Elo after each simulated game and adding a per-season draw of how wrong each rating is; a scratch run moved the playoff Brier score from 0.1305 to about 0.128 and the calibration slope from 0.74 to about 0.90. Tune the settings on one block of seasons and check them on the next with the backtest command (model-backtest-command.md), keep paired seasons in step (a separate random stream for rating draws), add a channel for pairs that differ only through later ratings so the shares still add up (BEAR-004), and keep the golden-week tests passing. This reverses 'Elo ratings are not updated inside a simulated season' in [decision 0003](../docs/decisions/0003-own-monte-carlo-simulator.md), so write a new decision record that supersedes that line, including whether a forced win counts as evidence about the team; Jim approves it. Needs model-backtest-command first.
