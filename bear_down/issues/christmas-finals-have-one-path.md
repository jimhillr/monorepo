---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-24
---

Check that Christmas Friday's three finals reach the site the same evening. The odds Container carries them, and it worked on its first real final: Texans at Eagles on Thursday 2026-12-24 was in the published odds 666 seconds after the live feed showed it final (`odds_tally` in [/infoz](https://api.bear-down.jimhillr.com/infoz): `written` 1, `wrote: true`), and the published key is the one `bear_down stale` makes from the `games.csv` with that score. The fallback, [bear-down-gameday.yml](../../.github/workflows/bear-down-gameday.yml), now has runs after each December 25 final, and its Sunday window (from 00:05 UTC) already covers Saturday's games.

The fallback is weak: GitHub starts about one scheduled run per game window, often hours late (none had started 100 minutes after Thursday's final), so it may bring a missed final only the next morning. After 05:15 UTC on Saturday 2026-12-26, read `odds_tally`: three more `waits` with `wrote: true` and `pending` 0 mean the Container carried Friday. An agent can read it; it needs no pass and no person. If a final is missing, find out why the Container missed it, and start the workflow by hand if no run has. Done when Friday's finals are on the page. Found by the [2026-12-24 audit](../docs/audits/2026-12-24-bear_down-requirements-reality.md).
