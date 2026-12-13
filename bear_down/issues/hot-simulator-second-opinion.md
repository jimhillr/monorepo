---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Prediction model
order: 56
added: 2026-12-13
---

Finding 4 of [the prediction model plan](../docs/plans/2026-12-prediction-model.md) measured flips against the hot simulator (Elo updated after each simulated game): 7% of clear Super Bowl picks and 9% of clear playoff picks turned around. [Decision 0016](../docs/decisions/0016-second-opinions-on-each-pick.md) asks three cheaper second opinions instead (Elo only, team strength 50 and 150 points wide), which turned around 3.2% and 1.0% of picks on 16 past weeks, so some of the hot simulator's flips go unlabeled. Add `Setting::Hot` to `core/src/robust.rs`: in that setting only, a simulated result moves the two teams' drawn strengths by K = 20 times the surprise, as `/mnt/project-files/bear_down/model-review-2026-12/sim-knobs.patch` did. Measure on the same 16 weeks how many more leans it makes and what it costs in build time with the harness in `/mnt/project-files/bear_down/pick-robustness-2026-12/`, and add it only if the leans it adds are more than noise (their swings point the other way by more than one standard error). Note decision 0013's point that a hot swing mixes what the game changes with what it tells us, and say in the lean line what it means for a fan ('if this result also says how good the teams really are').
