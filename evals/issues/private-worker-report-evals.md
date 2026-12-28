---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 22
added: 2026-12-28
---

Prove what private Workers do from the reports they already keep. Add an eval kind that names a report in `jhr-os-p1-qkefkb4y` (such as `reports/event-hub.json`) and fails when it is late, missing or says the work wasn't done. A health answer proves nothing.

The job runner's Worker reads the bucket and hands the file to its `evals-observe` step, as it does for the earlier results (`Runner::earlier` in `operate/job_runner/src/glue.rs`); the Container has no key to the bucket.

- **operate, 0 of 3 today:** the event hub's daily report has its log's head, each subscription and its alerts. That covers OPER-002. OPER-001 also needs how many events each subscription was sent. OPER-003 is a load promise, so it has no production check yet.
- **Backups:** RELY-002 can use the backup job's report once that job is on.

Done when OPER-001 or OPER-002 is green on an `observe` result, and a late report and one with an alert each turn it red in a test. Part of the [evals roadmap](../docs/roadmap.md).
