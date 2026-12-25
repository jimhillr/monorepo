---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Recover broken data"
order: 50
added: 2026-12-24
---

[reliability decision 0005](../decisions/0005-recover-a-product-whose-data-is-broken.md) item 12, after `s1` exists for Blue Eel ([to-do](../../../deploy/issues/three-d-25-s1-gate.md)). Write drill 0002 in `reliability/docs/drills/`: seed Blue Eel's `s1` database with generated data, land a change in `s1` that damages it, and run all six moves of the [runbook](../runbooks/recover-broken-data.md) against the clock, with a stand-in for each of Jim's approvals. Also restore to a clock time and check how far off it lands: on a database minutes old it was wrong twice out of three ([trial](../research/2026-12-database-restore-trial.md)). Record the time of each move, what was lost and what was won back, and fix the runbook where it was wrong. Add it to the job engine's schedule twice a year, with a scheduled-task doc. Done when the runbook's Rehearsed line names the drill and the whole run takes under 2 hours.
