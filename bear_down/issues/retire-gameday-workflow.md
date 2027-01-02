---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Odds on events / Phase 7: Start on a final"
order: 75
added: 2026-12-23
blocked_by: [bear_down/issues/odds-compute-container-seat.md, bear_down/issues/weeks-to-come-between-deploys.md]
---

Delete `.github/workflows/bear-down-gameday.yml` once the odds Container has carried a full Sunday ([odds-compute-container-seat](odds-compute-container-seat.md) step 4, first Sunday 2026-12-27). Its every-10-minutes game-day schedule is the biggest scheduled job left on GitHub Actions, and a private repository can't afford it ([private GitHub plan](../../forge/docs/plans/2026-12-private-github.md), "Where we are (2026-12-23)"). Before deleting, check that Sunday's finals reached D1 from the Oddsmaker alone (they did: [the counts read on 2026-12-28](odds-compute-container-seat.md), every `waits` entry `wrote: true`; the six games of 2026-12-24 to 26 are spread out, so they don't stand in for a Sunday) and that nothing the workflow still does (a release-cache refresh, a page prerender) is missed; move anything left to the live Worker. Standings and `results.json` no longer need a rebuild ([how](../docs/rooting-json.md#between-deploys)); check that `odds_tally.standings` counted every one of Sunday's finals (239 finals on 2026-12-28). Nor do Stats and Matchups (`odds_tally.stats` and `odds_tally.matchups`); `stats.json` still does, which no page of ours reads, and nflverse adds a game's stats overnight, after this workflow's last run, so deleting it loses nothing there. Update `.github/workflows/README.md`, the README badge table and `chores schedules` in the same PR. Done when the workflow is gone and the next game day's odds come from the Container alone.
