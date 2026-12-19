---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

BEAR-002 shows met, yet the page prints every swing with a `+` and the #1 pick's playoff number points the wrong way ([playoff-swing-says-which-way](playoff-swing-says-which-way.md), from today's live-ux audit). Its evals can't see the page: `games-ranked-by-swing` tests the CLI's sort and `live-guide-has-swings` only finds the key `"swing"` in `rooting.json`. Add a Playwright test (ci, and `@smoke` for cd) that reads the guide the page loaded and checks, for each pick on the Super Bowl and playoffs lists, that the shown percentage and its sign match that game's `champion` and `playoffs` swing for the team shown as the one to root for, and that the list is in swing order. Add it to BEAR-002 in `evals.toml`. Found by the [requirements-reality audit](../docs/audits/2026-12-05-bear_down-requirements-reality.md#3-bear-002-is-met-while-the-page-shows-the-wrong-sign).
