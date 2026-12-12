---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-11-27
---

The financial ledger from decision 0012 phase 1 (`cost money`, standards/docs/money.md) writes double-entry lines; keep it so as decision 0016 and the Accounting rules in standards/docs/cost.md ask: each statement line names the account it moves from and to, and a new cost check rule fails when an entry's postings don't sum to zero, when per-project income or expense doesn't sum to the statement's totals, or when the closing bank line differs from the balance Jim entered. Add a cost requirement and evals for it. Export the journal as Beancount, not hledger, per [cost decision 0003](../docs/decisions/0003-ledger-library-or-own-core.md): `cost money` also writes `ledger.beancount` (an `open` per account, one transaction per line with project and source metadata, a `balance` assertion per account at each month's close, USD from whole cents with no float), and a test reads it back with the `beancount-parser` crate (Unlicense) and fails when a transaction doesn't balance or a closing balance differs from `runway.json`. See ../../standards/docs/decisions/0016-holding-and-handling-money.md.
