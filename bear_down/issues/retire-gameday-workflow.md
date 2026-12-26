---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Odds on events / Phase 7: Start on a final"
order: 75
added: 2026-12-23
blocked_by: [bear_down/issues/odds-compute-container-seat.md, bear_down/issues/standings-follow-the-odds-service.md]
---

Delete `.github/workflows/bear-down-gameday.yml` once the odds Container has carried a full Sunday ([odds-compute-container-seat](odds-compute-container-seat.md) step 4, first Sunday 2026-12-27). Its every-10-minutes game-day schedule is the biggest scheduled job left on GitHub Actions, and a private repository can't afford it ([private GitHub plan](../../forge/docs/plans/2026-12-private-github.md), "Where we are (2026-12-23)"). Before deleting, check that Sunday's finals reached D1 from the Oddsmaker alone (`odds_tally` in `/infoz`: every `waits` entry says `wrote: true`; the six games of 2026-12-24 to 26 are spread out, so they don't stand in for a Sunday) and that nothing the workflow still does (a release-cache refresh, a page prerender) is missed; move anything left to the live Worker. One thing is known to be: Standings, `results.json` and Stats only follow a final when the site is rebuilt, so [standings-follow-the-odds-service](standings-follow-the-odds-service.md) comes first. Update `.github/workflows/README.md`, the README badge table and `chores schedules` in the same PR. Done when the workflow is gone and the next game day's odds come from the Container alone.
