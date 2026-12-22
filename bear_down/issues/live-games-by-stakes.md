---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Real time / Phase 4: The live picture"
order: 52
added: 2026-12-21
---

Order the games in progress by what is still at stake for the team right now, and add a "what if" tap on any game, from the [plan](../docs/plans/2026-12-real-time.md)'s estimate loop. A game's stake is its published swing times how uncertain it still is (from `bear_down_core::live_chance`: a blowout sinks, a one-score fourth quarter rises). The "what if" tap shows the team's odds and the playoff picture with that game flipped. Builds on the live estimate (`web/src/live_odds.rs`) and the playoff picture if the scores hold (done: `core/src/picture.rs`, `web/src/picture.rs`).
