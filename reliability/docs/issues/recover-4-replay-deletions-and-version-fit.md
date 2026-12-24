---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Recover broken data"
order: 40
added: 2026-12-24
---

[reliability decision 0005](../decisions/0005-recover-a-product-whose-data-is-broken.md) items 6 and 9, with [backups honor deletes](backups-honor-deletes.md), which this finishes for restores. Make Blue Eel's `restore/replay-deletes.sql` a `product_db` step every product gets: read deletions, consent withdrawals and account closures after a given minute from one database and apply them to another, before the product leaves `closed`. And make the version that fits findable: the deploy record of each version carries the newest migration it needs, and `chores delivery fits <target> --schema <NNNN>` names the newest version at or below it that passed its checks. Depends on the migration runner ([to-do](../../../deploy/issues/three-d-15-migrations-roll-back.md)). Done when both are commands in the [runbook](../runbooks/recover-broken-data.md) in place of the steps marked by hand.
