---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Backups / Phase 2: drills"
order: 20
added: 2026-11-28
---

Prove every month that a nightly copy loads ([decision 0004](../decisions/0004-backups-in-r2-with-a-key-nobody-holds.md#amendment-2026-12-24-what-was-built)). A job on the [job engine](../../../operate/job_engine/README.md), not in a forge, reads the newest copy of each database from R2 `jhr-os-p1-3c432btt`, checks its SHA-256 against the manifest, loads it into a scratch D1 database, runs `PRAGMA quick_check`, compares the rows per table with the manifest, empties the scratch database and reports only those numbers. It needs a bound scratch database, not a new token. A failure opens an incident (operate decision 0001). Record the results as the RELY-002 eval's production evidence, and feed [pane's restore test light](recover-7-pane-restore-test-light.md).
