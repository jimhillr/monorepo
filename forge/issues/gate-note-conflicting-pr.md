---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-09
---

Jim, 2026-12-09 04:00 UTC: "Is our gate broken?" after two approved PRs ([#1369](https://github.com/jimhillr/monorepo/pull/1369), [#1360](https://github.com/jimhillr/monorepo/pull/1360)) sat for 30 minutes. The gate was landing others; both PRs conflicted with main (one because #1364 landed 3 seconds after Jim approved #1369), and the coordinator skips a conflicting PR without saying so. When an approved PR can't land because it conflicts with main, the gate should comment once on it ("conflicts with main since <sha>; merge main in and ask for approval again"), like [gate-note-failed-lease](gate-note-failed-lease.md), and show it in `/v1/coordinator`. It must not count toward the 30-minute page, since nothing is broken.
