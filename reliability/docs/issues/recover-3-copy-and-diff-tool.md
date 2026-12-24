---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Recover broken data"
order: 30
added: 2026-12-24
---

[reliability decision 0005](../decisions/0005-recover-a-product-whose-data-is-broken.md) items 3, 10 and 11. Add `recover` commands to `product_db`'s admin CLI: `copy` (record the bookmark, export, load into a new evidence database with a resource record naming the incident, send the export to the backup store, compare row counts) and `diff` (evidence against restored, table by table: added, changed, removed after a given minute, as a report with counts and never row contents in logs). Each product declares, beside its migrations, which tables are history that can be put back as new rows. `merge` puts back rows from tables the broken change's diff never touched, skips anyone with a replayed deletion, and writes a record per row; everything else goes into a list for Jim. `chores` audit fails an evidence database older than 30 days. Done when a seeded loss on a local database is found by `diff` and put back by `merge`, and a deleted person's rows are not.
