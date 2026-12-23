---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-serve deletion (risk 0004)"
order: 10
added: 2026-12-23
---

Give every product soft delete and the 90-day sweep ([risk decision 0004](../../risk/docs/decisions/0004-self-serve-data-deletion.md), PRIV-301 to PRIV-303). A table declared with an owner column gets a `deleted_at` column from `product_db::migration`; `Select` leaves soft-deleted owners out by default (an explicit `including_deleted()` is only for the sweep, undo and restore); `soft_delete(owner)`, `undo(owner)` and `erase_now(owner)` write one batch; and `sweep(now)` erases owners 90 days past `deleted_at` (or marked erase-now) in bounded batches under the daily row budget, writing a deletion record (random ID, product, requested and erased dates, no email) that restores replay. Tests: a soft-deleted owner is invisible to every `Select`, undo brings everything back, the sweep erases exactly the due owners and stops at the budget.
