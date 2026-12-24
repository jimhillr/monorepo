---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Notice a moved game without a person reading the news. On 2026-12-22 the league moved four week 17 games and nflverse still listed the old slots two days later; `kickoffs_to_check` in [watch-freshness.json](../docs/watch-freshness-json.md) flags one only when somebody has already corrected its channel. The live Worker already reads every kickoff from yesterday to six days ahead from BALLDONTLIE ([balldontlie.rs](../live/src/balldontlie.rs)), so compare each scheduled game's `kickoff` with the guide's `gameday` and `gametime` and raise the difference where the evals see it, as a count and game ids only, never BALLDONTLIE's times as an open feed ([cost decision 0005](../../cost/docs/decisions/)). First check on real replies how soon BALLDONTLIE shows a move and what it lists for a game with no time yet, so a placeholder isn't reported as a move. Done when a test moves a kickoff in the reply and the check names the game.
