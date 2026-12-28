---
kind: todo
priority: priority
tags: [agent-generated]
epic: Provable picks
order: 24
blocked_by: [bear_down/issues/provable-6-limit-on-strength-of-victory.md]
added: 2026-12-28
---

Step 5 of [proven picks from week 1](../docs/plans/2026-12-picks-from-week-one.md): make the tables of `bear_down_clinch::swing` (`clinch/src/swing/`) a proof. Carry both results of the game through the tables together, and follow the tables of the two teams that play together. Work out common games in every tie. Follow one unsettled tie of two teams the same way after both results, and give anything messier to whoever hurts the pick, until the real rules for ties of three or more are in (sweeps, starting again when a team drops out, one team at a time from each division). Count a game that already ended tied as half a win for each team, not as a coin toss (2026 has one before week 15). Take the proven limit on strength of victory off the swing. Then let `side` ask the tables where the tree runs out of work: one method, and the answer says which proof it rests on. Checks: the lower bound is never above the swing over every finish of small seasons, and it agrees with the tree wherever both give an answer. At most 10 minutes for all 32 teams on four cores, and no simulation (Jim, 2026-12-28). Report how many of each team's games are settled in weeks 1, 5, 9, 13, 15 and 16 of three seasons. Then update decision 0027, point 10, its proof and the fans' page.
