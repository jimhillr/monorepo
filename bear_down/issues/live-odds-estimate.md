---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Real time / Phase 4: The live picture"
order: 50
added: 2026-12-21
---

Show the team's live odds while games are on, from the [plan](../docs/plans/2026-12-real-time.md)'s estimate loop. For each game in progress, turn the live score (`web/src/live.rs`: margin, period, clock, possession) and the game's pregame line from the guide into a win chance with `bear_down_core::live_chance::home_win_chance` (scored in the [model scorecard](../docs/model-scorecard.md#in-game-win-chances)), then move the team's playoff and Super Bowl odds along that game's published swing (its odds if the home team wins and if the away team wins). Always labeled an estimate with its age, replaced by the next simulation, and never changes a pick. Mirror any new markup in the prerender (`cli/src/places/`) and add e2e tests with a fixed clock. Needs BEAR-015 live scores (done).
