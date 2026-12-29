---
kind: todo
priority: priority
tags: [agent-generated]
epic: Provable picks
order: 42
added: 2026-12-29
---

Picks and Schedule show the proven sides of the week being played ([decision 0027](../docs/decisions/0027-a-pick-is-proven-from-stated-axioms.md), point 10). Two places still use the estimates, so they can name another side than the page did. (1) Past weeks: their guides have no `proven`. The page already reads it where it is, so `fill_one` in `cli/src/archive/certain.rs` only has to add it from the results before the week. Measured 2026-12-28 on 4 cores for all 32 teams: 5 s for week 5, 36 s for week 14, 94 s for week 15, 64 s for week 16. That is too much for every deploy, so skip a guide whose `proven.version` is already the one in use (`clinch/src/version.rs`). (2) A finished game's "good" or "bad" on Schedule, and what we said before it, come from `played[].champion`, the estimate from before the week. Take the proven side from before the week's first game where there is one. Until then a fan can root for the Bills with us and read that their win was bad. Test both with a past week whose proven side and estimate differ.
