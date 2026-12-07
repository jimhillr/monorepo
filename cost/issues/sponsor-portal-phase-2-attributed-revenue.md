---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 30
added: 2026-12-06
---

Teach the money run to read settled Stripe payments with the read-only key and book them by attribution ([plan](../docs/plans/2026-12-sponsorship-portal.md#attribution-without-tracking)): `[[revenue]]` with `project`, `placement`, `source = "sponsor:stripe:<id>"` and `received_by = "jim"`; the processor fee as that project's expense; refunds and disputes as negative revenue plus their fee; "all apps" gifts split equally across the listed apps with remainder cents one each in name order. Book through `asset:stripe` (money Stripe holds before payout) and each payout as a transfer from `asset:stripe` to `asset:held-by-jim` (later `asset:bank`), with the two reconciliations in the [plan](../docs/plans/2026-12-sponsorship-portal.md#one-path-in-and-how-it-reconciles): daily, the ledger's `asset:stripe` equals Stripe's balance; monthly, each Stripe bank deposit matches one payout. List any movement without the portal's attribution in the PR for Jim instead of booking it. Every entry's postings sum to zero (ledger balance check). Add the dispute breaker: at `disputes_per_30_days` the run opens a PR turning every card seat off in `sponsor/seats.toml` and asks Jim. Add a cost requirement and evals. $0, about one session.
