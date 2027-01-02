---
kind: todo
priority: priority
tags: [agent-generated]
epic: Exact clinching
order: 45
added: 2026-12-27
---

`clinch/src/stake.rs` proves what a game can do to a goal, or says it ran out of time. It mostly runs out in wild card races with many teams level: on week 16 of 2026, 135 of the 180 playoff answers. Three ways on, best first. (1) Ties of three or more teams that go to strength: `pair_ties` gives up on them. (2) Wild cards: prove the claim one conference race at a time in place of one tree over all of it. (3) Name what a game would have to move: Buccaneers at Falcons can only move the Bears' strength of schedule for the No. 1 seed, and stays unknown. Then ask for four games left, not three. Keep the time under a tenth more than today's for all 32 teams on the slowest week, and hold every new proof against `clinch/src/stake_tests.rs`. Also show the finishes behind "It depends on other games" (`pair::ends` has both), once Jim has seen a picture of it.

The magic numbers run out of time too. A rival its own number keeps below the team no longer has its games played out ("A number keeps its rival apart" in [decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md#a-number-keeps-its-rival-apart-exact-12-2027-01-02)), which took the numbers not shown to be as low as they go from 623 of 14,296 to 412. What is left is mostly the No. 2 and No. 3 seeds: the teams of the divisions the numbers are not counted against have no cap, and each of their games is a branch until the team is fixed or apart. Two ways on. (1) Split on the capped rival that can finish level first: its branches below the team end at once, and only the level ones go on to the uncapped teams (tried: 2 more numbers of 49 three weeks before the end of 2021, for a tenth more time, so it needs more than the order). (2) Prove once, for each way the level rival's games can go, which uncapped teams can change its tie with ours, and leave the others open. More positions is not the way: five times as many settles 11 of those 49 and takes three and a half times as long. `clinch-truth numbers` counts them, and `clinch-truth aimed` holds every new proof against finishes that reach the numbers.
