---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Recover broken data"
order: 60
added: 2026-12-24
---

[reliability decision 0005](../decisions/0005-recover-a-product-whose-data-is-broken.md) item 14, the Backups light (Jim, 2026-12-24: "lights in our pane dashboard showing ... if we have appropriate backups per our plans"). A job on the job engine reads the [backup inventory](../backups/inventory.md) and, for each database and store, checks that point-in-time restore reaches back its full window and that the backup store holds an export no older than its plan allows that decrypts and loads; it also fails anything live that the inventory doesn't list ([inventory check](backups-phase-2-inventory-check.md)). It writes one report; pane shows it as a "Backups" row in the Data group of `standards/repo-health.toml`, with a drill-down per database (newest export, its age, the window). Green, yellow and red as the decision says. It ships red while [nightly exports](backups-phase-1-d1-exports.md) are unbuilt, and says which databases are uncovered. Done when the light is on pane's Health page and turns red in a test where one database's export is a day late.
