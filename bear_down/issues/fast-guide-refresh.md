---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Real time / Phase 3: Fast guide"
order: 40
added: 2026-12-06
---

Get a final score into every team's guide within about 5 minutes, from the [plan](../docs/plans/2026-12-real-time.md). Measured on 2026-12-06: one team's guide took 82 seconds on one core and the whole Bear Down job about 20 minutes. Step 1 landed 2026-12-13: the seasons are simulated once for all 32 teams (`bear_down_core::simulate_each`) and each week's games run in parallel, with every guide byte-identical to the old per-team runs; on 4 cores the 32 guides went from 6 min 25 s to 20 s, and the whole data build (guides plus the archive) to 2 min 37 s, of which the archive's 13 past weeks are now 2 min 17 s. Since 2026-12-13 the archive holds every team's past weeks (any-team archive), which makes it about 5 min 48 s on 4 cores and the whole data build about 6 min, so step 2's reuse of past weeks matters more. Steps left, each its own PR: (2) split the data build from the app build, so a game-day run reuses the bundle built for the current `main` commit and regenerates only the JSON and the prerendered page, still as a deploy of that commit; in that run, rebuild only the archive week a new final completes and keep the other past weeks from the live site, which brings the data build under a minute; (3) [bear-down-gameday.yml](../../.github/workflows/bear-down-gameday.yml) already skips the rebuild unless `bear_down stale` finds a final for a game the live guide lists; once the rebuild is fast, start it every 10 minutes in game windows instead of hourly; (4) once [live-scores-service](live-scores-service.md) is live, take finals from our own feed when both sources agree, marked provisional until nflverse has them. Steps 2 and 3 need nothing from phase 2. Update the user guide's timing when each lands.
