---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Each game shows its day as an ISO date ("2026-11-29 · 49ers 59% to win") with no weekday or kickoff time, and a game already played stays in the list until the nightly rebuild. Carry nflverse's `gametime` into `rooting.json`, show "Sun 1:00 PM ET" style times, and mark a game whose kickoff has passed ("Final" once the score is in, otherwise "In progress") so fans aren't told whom to root for in a finished game. Found by the [live-ux audit](../docs/audits/2026-11-29-bear_down-live-ux.md).
