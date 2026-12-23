---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-serve deletion (risk 0004)"
order: 50
added: 2026-12-23
---

Make backups keep the deletion promise ([risk decision 0004](../../../risk/docs/decisions/0004-self-serve-data-deletion.md), PRIV-401 to PRIV-403). In the nightly export ([backups phase 1](backups-phase-1-d1-exports.md)), skip rows whose owner is soft-deleted; in every product's restore, replay the deletion records before it serves (Blue Eel's `restore/replay-deletes.sql` is the model; make it a `product_db` step) (records keep `owner_hash`, `product_db::deletion::owner_hash` of the account ID, so the step hashes each restored owner and erases the matches; and drop records once the last backup that could hold their data has expired, PRIV-304); and write the longest time a deleted person's data can sit in a locked backup (today weeklies are locked a year, [decision 0004](../decisions/0004-backups-in-r2-with-a-key-nobody-holds.md)) into the standard privacy page. If Jim wants a shorter bound, shorten the weekly lock in the same PR.
