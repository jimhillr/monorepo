---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Real time / Phase 3: Fast guide"
order: 40
added: 2026-12-06
---

Get a final score into every team's guide within about 5 minutes, from the [plan](../docs/plans/2026-12-real-time.md). Measured on 2026-12-06: one team's guide takes 82 seconds on one core and the whole Bear Down job about 20 minutes. Steps, each its own PR: (1) profile `bear_down_cli` and simulate the seasons once for all 32 teams instead of once per team, with the golden tests and `bear_down backtest` unchanged, aiming for every guide in under 2 minutes on a runner; (2) split the data build from the app build, so a game-day run reuses the bundle built for the current `main` commit and regenerates only the JSON and the prerendered page, still as a deploy of that commit; (3) [bear-down-gameday.yml](../../.github/workflows/bear-down-gameday.yml) already skips the rebuild unless `bear_down stale` finds a final for a game the live guide lists; once the rebuild is fast, start it every 10 minutes in game windows instead of hourly; (4) once [live-scores-service](live-scores-service.md) is live, take finals from our own feed when both sources agree, marked provisional until nflverse has them. Steps 1 to 3 need nothing from phase 2. Update the user guide's timing when each lands.
