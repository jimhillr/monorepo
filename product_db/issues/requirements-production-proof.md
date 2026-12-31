---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 20
added: 2026-12-29
---

Prove product_db's musts in a live product ([requirements](../docs/requirements.md)). Only PRDB-002 has a production eval: Bear Down's record, written by its live Worker and found by its next deploy. EVL-004 warns about PRDB-001, 003, 004, 005 and 009, which have only `ci` evals. No live check that exists today touches them, so none was named.

What would ([evals decision 0001](../../evals/docs/decisions/0001-what-counts-as-production.md)):

- **PRDB-001, 003 and 004: one daily self-check in a live product.** Bear Down's Worker already wakes daily to sweep. On rows of its own marked as made up, it writes a note holding an attack and reads it back, writes past a tiny budget and sees it refused with nothing kept, and deletes, restores and erases a made-up person. It reports pass or fail for each, with nothing about anyone, where the daily check reads it (`http`, then `used-by` here; see [private Workers' reports](../../evals/issues/private-worker-report-evals.md)). Its rows count against the day's budget, so keep it under 50.
- **PRDB-005: a [`rule` eval](../../standards/docs/evals.md#rule-evals)** that reads every `wrangler.toml` on `main` and fails when two Workers of different projects bind the same database.
- **PRDB-009** can join the self-check: it opens a made-up request, closes it and reads the row back without its email.

The `should`s and the `could` come from to-dos that exist: PRDB-007 from the [live schema check](schema-docs-and-drift-check.md), PRDB-008 from the [usage report](usage-report.md). PRDB-006 can join the self-check. Part of the [evals roadmap](../../evals/docs/roadmap.md).
