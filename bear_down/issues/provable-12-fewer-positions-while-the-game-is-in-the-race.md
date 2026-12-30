---
kind: todo
priority: priority
tags: [agent-generated]
epic: Provable picks
order: 23
added: 2026-12-29
---

For [proven picks from week 1](../docs/plans/2026-12-picks-from-week-one.md#what-the-limit-on-strength-of-victory-gives): what stops `bear_down_clinch::side` four and five weeks from the end is the number of positions in the merged sum (`clinch/src/side/merge.rs`), not the ties at its ends. Before week 15 of 2024, 250 of the 298 questions that reach the merged sum have more than the 250,000 positions a search may make, and in the Steelers' games with a team still in the race more than 8 positions in 10 come while that team can still end level with ours. So find what makes two such positions one. Measure first, for one team and one game: how many positions differ only in the wins over teams that no tie can come down to, in the order of teams already surely ahead, or in games of teams that can no longer end level with ours and aren't in the game. Then write the lemma that lets them be added up once, with its proof, and hold it to every finish of small seasons and to the tree wherever both finish, as `the_merged_sum_agrees_with_the_tree` does. It changes answers, so it is a new version and a score ([decision 0030](../docs/decisions/0030-picks-have-versions-and-a-score.md)). Report the games settled before weeks 13 to 16 of the five scored seasons, before and after, and the slowest week. No simulation and no week number in the rule (Jim, 2026-12-28).
