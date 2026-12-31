---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Provable picks
order: 26
added: 2026-12-30
---

Close more of the ties [the whole-season sum](../docs/plans/2026-12-whole-season-in-parts.md#what-the-open-ties-leave) leaves open, before any run of it is paid for. Before week 1 it is exact up to conference record and leaves about 4.5 points of the Bears' playoff chance unsettled, which is more than most games move it, so it would prove only about a quarter of the games. The next step of the rules between divisions is common games: let a division's lines (`whole_sum/src/key.rs`) carry each front team's record against the opponents it shares with the other fronts, and let `seed::first` use it. Measure how many more lines that makes, the time of a part before weeks 1, 5 and 9 with `whole-sum`, and the chance left open on the same 24 parts, and put all three in the plan. The checks of `whole_sum/src/tests.rs` against every finish stay as they are and must find more chances exact. Two smaller things on the way: keep the other pair's sums for a conference so parts share them, and make patterns coarser (teams of one division are never compared with each other). Only if the open chance before week 1 comes under about a point and a team under about 500 core-hours is the rest worth a proposal to Jim: the swing of each of the week's games and what it would add to the picks next to `clinch/src/swing`. Strength of victory stays out: it reads every game of the league at once. Nothing is played out at random and no week number in the rule.
