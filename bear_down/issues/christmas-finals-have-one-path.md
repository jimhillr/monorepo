---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-24
---

A final from Christmas Friday reaches the site only if the odds Container works, and its first real run is Thursday 2026-12-24's game (`odds_tally` in [/infoz](https://api.bear-down.jimhillr.com/infoz) was all zeros that morning). The fallback, [bear-down-gameday.yml](../../.github/workflows/bear-down-gameday.yml), has no window for Friday's three games (18:00, 21:30 and 01:15 UTC): its next one opens at 00:05 UTC on Sunday 2026-12-27, about 27 hours after Packers at Bears ends, unless something else deploys the site. After about 04:30 UTC on Friday, read `odds_tally`: `written` and a `waits` entry with `wrote: true` mean the Container carried the final. If it didn't, start the workflow by hand after each Friday final and after Saturday's 21:30 UTC game. Then either add the Friday and Saturday windows for late December, or record in [odds-compute-container-seat](odds-compute-container-seat.md) that the Container is trusted alone. Done when Friday's finals are on the page the same evening. Found by the [2026-12-24 audit](../docs/audits/2026-12-24-bear_down-requirements-reality.md).
