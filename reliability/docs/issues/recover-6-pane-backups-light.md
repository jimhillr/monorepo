---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Recover broken data"
order: 60
added: 2026-12-24
---

[reliability decision 0005](../decisions/0005-recover-a-product-whose-data-is-broken.md) item 14, the Backups light (Jim, 2026-12-24: "lights in our pane dashboard showing ... if we have appropriate backups per our plans"). A job on the job engine reads the [backup inventory](../backups/inventory.md) and, for each database and store, checks that point-in-time restore reaches back its full window and that the backup store holds a copy no older than its plan allows; it also fails anything live that the inventory doesn't list (every database a `wrangler.toml` names is listed already: the [`backup-inventory` rule](../../../standards/docs/evals.md#rule-evals)). The nightly job's own report (`reports/database-backup.json`: status, each database's file, size, rows and time) has most of this already, but it can't say that the job never ran, so the light also turns red, and someone is told, when the newest copy is over 26 hours old. It writes one report; pane shows it as a "Backups" row in the Data group of `standards/repo-health.toml`, with a drill-down per database (newest export, its age, the window). Green, yellow and red as the decision says. Done when the light is on pane's Health page and turns red in a test where one database's export is a day late.
