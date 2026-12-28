---
kind: todo
priority: priority
tags: [agent-generated]
epic: Provable picks
order: 22
added: 2026-12-27
---

Step 2 of [proven picks from week 1](../docs/plans/2026-12-picks-from-week-one.md): replace the coin toss in `bear_down_clinch::swing` (`clinch/src/swing/`), so that an early side is a proof. Carry both results of the game through the tables together, and give each place where a tie isn't worked out to whoever hurts the pick, the same tie the same way after both results. Use the real rules for ties of three or more (sweeps, starting again when a team drops out, and one team at a time from each division). Count a game that already ended tied as half a win for each team, not as a coin toss (2026 has one before week 15). Then work out common games. For strength of victory, which the game itself can move, prove a limit on how often it changes who is ahead and take it off the swing. Measure after each part how many sides hold in weeks 1, 5, 9, 13, 15 and 16 of three seasons, and the run time; the plan's estimate for week 1 of 2026 is 141 of 288 without common games and 209 with them, before the limit is taken off. Checks: the lower bound is never above the full rules in a random simulation, and it agrees with the tree of provable-2 wherever both give an answer. Then change decision 0027 and its proof, and bring Jim the wording.
