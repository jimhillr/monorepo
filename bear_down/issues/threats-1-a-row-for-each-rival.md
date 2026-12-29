---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Biggest threats
order: 10
added: 2026-12-29
---

Step 1 of [a team's biggest threats](../docs/plans/2026-12-biggest-threats.md#a-rivals-row): work out a row for each rival of a team's conference in `bear_down_clinch::swing`. For each game left that isn't the team's own, split the swing by which of its two teams ends next to ours (level or one win short, the game left out): only the home team, only the away team, or both. A rival's row is the sum of its parts over its games left, one cell for each of the seven lines between seeds, and a total with the bracket's worths. Add a `bear_down threats --team <team> --week <week>` command that prints the rows, biggest total first, with the 1 seed (lines 1 to 3), the division (line 4) and a wild card (lines 5 to 7) apart, this week's term, and `swing::BASIS` first. Checks: for every game, away part less home part plus the game between them equals the swing that `swings` prints, line by line; a game against the other conference has its whole swing in the rival's part; the same as every finish of small seasons. Measure the time for one team and for all 32 before week 1 and say it in the plan, which guesses three times the swings' work. Nothing is played out at random, no week number in the rule, no pick changes and no page reads it. Put the Bears' rows before week 1 of 2026 in the plan in place of the one-game table.
