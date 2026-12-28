---
kind: todo
priority: priority
tags: [agent-generated]
epic: Provable picks
order: 21
added: 2026-12-28
---

Step 3 of [proven picks from week 1](../docs/plans/2026-12-picks-from-week-one.md#a-few-numbers-for-each-team-not-every-path), from Jim's idea on 2026-12-28 to track a small number for each team instead of every path. In `bear_down_clinch::side` (`clinch/src/side/`), merge positions that can't be told apart before strength of victory, where today's tree follows each path on its own. A position is our own wins and, for each rival of the conference, its distance from us; a rival that can't end level with us after either result of the game counts only as ahead or behind, by division; one that still can keeps its conference, division and common game records and the results between such teams. Watch common games in ties of three or more, whose set of opponents depends on who is tied. Go through one team's games at a time, nearest to us first. The sets of strength margins then run once for each merged position. In a proof, a position seen before points back to it, and the checker checks that the two are the same. Checks: the same answers as every finish of small seasons and as the tree wherever it finishes. Report how many of each team's games are settled before weeks 13 to 18 of three seasons, and the time, before and after. No simulation and no week number in the rule.
