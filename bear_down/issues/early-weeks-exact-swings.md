---
kind: todo
priority: priority
tags: [agent-generated]
epic: Provable picks
order: 21
blocked_by: [bear_down/issues/provable-1-the-yearly-curve.md]
added: 2026-12-27
---

Step 1 of [proven picks from week 1](../docs/plans/2026-12-picks-from-week-one.md). In `bear_down/clinch`, work out each game's swing for all 32 teams in any week by divide and conquer: a table for each division, two divisions joined over their 16 games, and the two pairs joined over the four loops of same-place games. The starting record (last season's, or all teams equal) is a setting; Jim chooses. Extend the yearly curve of provable-1 to the whole season, and choose the 10 games and the 0.4 out of sample. Refuse a season whose schedule doesn't have the league's shape (2022, with a game never played). Tests: against a listing of every finish on a small made-up remainder of a season, and the plan's counts for week 1 of 2026. The output says that ties past conference record count as a coin toss, it is never called proven, and it is refused from week 15 on, where that gave wrong sides. Nothing on a page changes.
