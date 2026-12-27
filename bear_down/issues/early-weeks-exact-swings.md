---
kind: todo
priority: priority
tags: [agent-generated]
epic: Provable picks
order: 21
added: 2026-12-27
---

Step 1 of [proven picks from week 1](../docs/plans/2026-12-picks-from-week-one.md). In `bear_down/clinch`, work out each game's swing for all 32 teams in any week by divide and conquer: a table for each division, two divisions joined over their 16 games, and the two pairs joined over the four loops of same-place games. The chances come from `Yearly::season_chance` in `bear_down_clinch::curve`, which starts each team from last season's record, toned down (Jim, 2026-12-27); a file that isn't for the season (`Yearly::is_for`) is refused. Refuse a season whose schedule doesn't have the league's shape (2022, with a game never played). Tests: against a listing of every finish on a small made-up remainder of a season, and the plan's counts for week 1 of 2026. The output says that ties past conference record count as a coin toss, it is never called proven, and it is refused from week 15 on, where that gave wrong sides. Nothing on a page changes.
