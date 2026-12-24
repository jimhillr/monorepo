---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Recover broken data"
order: 70
added: 2026-12-24
---

[reliability decision 0005](../decisions/0005-recover-a-product-whose-data-is-broken.md) item 14, the Restore test light (Jim, 2026-12-24: "lights in our pane dashboard showing when we last did a test"). Every drill, the playbook drill in `s1` ([to-do](recover-5-drill-in-s1.md)) and the monthly export drill ([to-do](backups-phase-2-restore-drill.md)), writes a result file with its date, what it restored, how long each move took and pass or fail. Pane shows a "Restore test" row in the Data group of `standards/repo-health.toml` with both dates: green within 190 days of a passing playbook drill and 35 days of a passing export drill, yellow past that, red at 270 and 60 days, after a failure, or when there has never been one. Until the drills write their own results, the row is a `review` row dated by the PR that records a drill held by hand. It ships red: no drill has been held. Done when the light is on pane and a recorded drill turns it green.
