---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Rebuild [the injuries page](https://bear-down.jimhillr.com/injuries) every day in season. nflverse updates its file daily (about 2 AM ET), but the page is only written when the site is: on a change to Bear Down, on Sunday morning ([weekly-cd.yml](../../.github/workflows/weekly-cd.yml)) and after a final on game days. So without a deploy, a Thursday, Friday or Saturday game can kick off with its players still **Not known yet**, though the final report came out the day before or earlier. Prefer our own job engine to a forge schedule, and refresh only the data, as the game-day runs do ([retro](../docs/retros/2026-12-22-fast-guide-refresh.md)). Price it first: a rebuild that leaves the odds' inputs alone should compute no new odds.
