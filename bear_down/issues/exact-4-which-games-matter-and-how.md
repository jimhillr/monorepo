---
kind: todo
priority: priority
tags: [agent-generated]
epic: Exact clinching
order: 40
blocked_by: [bear_down/issues/exact-3-strength-of-victory-and-schedule.md]
added: 2026-12-26
---

What each game can do is done (`clinch/src/stake.rs`, "Which games matter" in the decision). Left here is point 7 of [decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md). A magic number is proven valid (that many results are enough) and not proven tight (one fewer isn't). Add the second proof: for each row, a finish that uses one fewer of each result it counts and misses the goal, checked by playing it, as `needs` already does for an open goal. Where there is no such finish, lower the number. Where time runs out, keep the number and count it. Which divisions a No. 2 or No. 3 seed is counted against is the search's choice; say so in the count, and try the others. Write into the decision how many numbers of the last three weeks of 2004 to 2025 are tight, too high and unknown.
