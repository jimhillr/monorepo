---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Odds on events / Phase 7: Start on a final"
order: 75
added: 2026-12-23
---

Delete `.github/workflows/bear-down-gameday.yml` once the odds Container has carried a full Sunday ([odds-compute-container-seat](odds-compute-container-seat.md) step 4, first Sunday 2026-12-27). Its every-10-minutes game-day schedule is the biggest scheduled job left on GitHub Actions, and a private repository can't afford it ([private GitHub plan](../../forge/docs/plans/2026-12-private-github.md), "Where we are (2026-12-23)"). Before deleting, check that Sunday's finals reached D1 from the Oddsmaker alone (its `/infoz` counts and the D1 rows' times) and that nothing the workflow still does (a release-cache refresh, a page prerender) is missed; move anything left to the live Worker. Update `.github/workflows/README.md`, the README badge table and `chores schedules` in the same PR. Done when the workflow is gone and the next game day's odds come from the Container alone.
