---
kind: fix
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-08 gate-split-main
order: 10
added: 2026-12-08
---

When the coordinator fails a land lease for a change (a conflict, a forge that declined main), it sets the change's `blocked` reason and tells no one: [#1299](https://github.com/jimhillr/monorepo/pull/1299) sat approved with no note after its lease failed at 13:09 UTC on 2026-12-08 ([incident](../../operate/docs/incidents/2026-12-08-gate-split-main.md)). Comment once on the pull request or MR with the reason and what to do, as the gate already does for a stop (`State::to_alert`), and once more when it is unblocked.
