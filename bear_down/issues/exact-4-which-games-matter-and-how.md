---
kind: todo
priority: priority
tags: [agent-generated]
epic: Exact clinching
order: 40
blocked_by: [bear_down/issues/exact-3-strength-of-victory-and-schedule.md, bear_down/issues/scenarios-1-what-each-result-does.md]
added: 2026-12-26
---

Points 1, 7 and 8 of [decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md), and what decision 0025 reads. For every team, goal and game left this week: its class from Theorem A (record, strength, points only), whether it decides the goal (two finishes that differ only in that game), whether it can't matter, the depth it matters at, and whether a side never hurts or the game is mixed. Publish magic numbers only when valid and tight, in the ledgers that `scenarios-1` already writes for each result of each game (it adds to `clinch.moves`, it doesn't replace it). Keep the three answers apart in the certificates, in `rooting.json` and in the page's words: proven, "it depends" (with its finishes: four for a mixed game) and "ran out of time" (no certificate). Build the finishes for "it depends" on purpose instead of searching for them. First measure the time for all 32 teams on the slowest week in the tests and set a limit; past it the answer is "ran out of time". Extend the every-finish check to these claims.
