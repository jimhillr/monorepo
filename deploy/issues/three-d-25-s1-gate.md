---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 25
added: 2026-12-24
---

The `s1` gate of [deploy decision 0004](../docs/decisions/0004-deploy-deliver-distribute.md), items 21 to 26, after the tasks are split ([to-do](three-d-20-split-deploy-from-deliver.md)). Three parts, one PR each. First, `chores delivery s1`: read a landing's diff and set the `s1` attention tag by the table in item 22 (contract migrations and other rollback barriers, migrations on tables a product's `docs/privacy.toml` names, stored formats and encryption at rest, deletion and retention code, the access tables and tenant scoping, a stateful resource replaced in an infra plan), with a test per row and one proving an expand-only migration on a table without personal data does not earn it. Second, the run itself for Blue Eel: an `s1` Worker and database from IaC with resource IDs, a seeded generator that fills the schema to production's row counts (numbers read from production, never content), Blue Eel's invariants in its own project, and the steps of item 23 (migrate and time it, N-1 and N side by side, shift back after writes, invariants before and after, restore from the bookmark for a contract migration), inside 15 minutes, one run per target, a newer landing replacing a waiting one. Third, pane shows how many landings earned `s1` and how long each took. Then one to-do per other product with state. Done when a seeded bad backfill on Blue Eel is stopped in `s1` and never deployed, and an ordinary landing deploys without touching `s1`.
