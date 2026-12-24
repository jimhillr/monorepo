---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 15
added: 2026-12-24
---

[deploy decision 0004](../docs/decisions/0004-deploy-deliver-distribute.md) items 28, 29 and 31, [ZDD-004 and ZDD-009](../docs/zero-downtime.md); starts once Jim has accepted the decision. Give `product_db` a migration runner that applies `NNNN_<name>.up.sql` and `.down.sql` pairs, forward or back to a named migration, and records each step in a table in the same database (Wrangler's `d1 migrations apply` only goes forward; the runner may still call `wrangler d1 execute`, deploy decision 0003). Add the helper for a remove: move what it takes out into a `retired_` table, restore it in the down, and a purge migration that drops the copy. Merge checks on a local database: up then down leaves the schema as it was; up, down, up works; a remove's down brings its rows back. Existing migrations (8 projects) get a down file each, or a line in a baseline that only shrinks saying why not. Deletion code in `product_db` must erase from retired copies too, with a test. Done when Blue Eel's database can be taken back three migrations and forward again on a local D1 with its tests green at each stop.
