---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

BEAR-001 accepts that every game left in the week appears once and that the Bears' own game is always a pick, but its cargo eval `every-game-has-a-verdict` (`every_game_is_explained_from_what_was_measured`) only checks each game in the guide has a verdict: a game dropped from the guide would pass. The checks exist elsewhere: `golden_week_2018_week_17` asserts 16 games and the Bears' own game as a pick, and `any_team_gets_its_own_guide` checks the own game for the Steelers. Add an assertion that the guide's game ids equal the week's unplayed games from the schedule, and list the golden test under BEAR-001 too. Found by the [requirements-reality audit](../docs/audits/2026-12-05-bear_down-requirements-reality.md#5-bear-001-evals-would-pass-with-a-game-missing).
