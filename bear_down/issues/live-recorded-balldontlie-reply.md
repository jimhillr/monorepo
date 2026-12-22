---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Real time / Phase 2: Live scores"
order: 21
added: 2026-12-13
---

Prove the live Worker's BALLDONTLIE adapter against a real reply. `live/fixtures/balldontlie-games.json` was written by hand from BALLDONTLIE's docs; replace it with a reply recorded during a game (one with games scheduled, in progress, at halftime and final, ideally one in overtime or delayed) and check the `status` and `period` text `live/src/balldontlie.rs` maps against it, adding a test per state. On 2026-12-13, the first game day, the reader worked end to end; BALLDONTLIE marked the 1 PM games started a few minutes after kickoff and the page showed "In progress" from its own kickoff clock meanwhile (thread "Ship Bear Down live scores"), so record when that lag ends too. The key lives only in the Worker secret `BALLDONTLIE_API_KEY` and the Worker keeps no logs, and agents never hold the key (secrets/AGENTS.md), so the reply has to come from the Worker or from Jim. Either add a route to the Durable Object that returns its last raw reply only while a variable set for one game day is on (and say so in the risk model), or write a human task with a runbook asking Jim, the key's holder, to save one reply during a game. Commit only the games, no account or key data.

Jim (2026-12-22) chose the first option: the Worker saves its own reply. Add the Durable Object route that returns its last raw BALLDONTLIE reply only while a variable set for one game day is on, say so in the risk model, and record the reply from it. No human task.
