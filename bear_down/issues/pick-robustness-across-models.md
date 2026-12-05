---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Prediction model
order: 50
added: 2026-12-05
---

A pick is called clear when its swing beats two standard errors of the simulation, which measures noise, not whether the model is right: across 232 past games, 7% of clear Super Bowl picks and 9% of clear playoff picks pointed the other way under a different, better-calibrated simulator setting ([the prediction model plan](../docs/plans/2026-12-prediction-model.md), finding 4). In `simulate` (or the CLI), measure each game's swing under two or three alternative settings (for example Elo-only win chances, and ratings with more or less uncertainty) at a lower simulation count, write whether the pick's direction holds into `rooting.json`, and have the page show a pick that flips as a lean ('probably the Packers; depends on how good the Lions really are') instead of a firm pick. Add a test that a game whose direction differs between settings is never labelled firm. Do it after simulate-team-strength-uncertainty, since that changes the baseline.
