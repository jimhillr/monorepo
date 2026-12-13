---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Real time / Phase 4: The live picture"
order: 50
added: 2026-12-06
---

Work out the live picture in the fan's browser, from the [plan](../docs/plans/2026-12-real-time.md)'s estimate loop. (1) An in-game win chance model in `bear_down_core` (score margin, time left, possession, pregame line), scored against past seasons from nflverse play-by-play and added to the [model scorecard](../docs/model-scorecard.md) before it ships. (2) Live odds for the team: the guide's odds moved along each game's published swing by its live win chance, always labeled an estimate and replaced by the next simulation; it never changes a pick. (3) The playoff picture if scores hold, from `bear_down_core`'s standings compiled into the page, within the page's size budget (WEB-3xx). (4) Games ordered by what is still at stake right now, and a "what if" tap on any game. Builds on the live scores on the page (BEAR-015, `web/src/live.rs`).
