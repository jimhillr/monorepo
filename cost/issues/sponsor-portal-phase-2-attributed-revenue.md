---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 30
added: 2026-12-06
---

Teach the money run to read settled Stripe payments with the read-only key and book them by attribution ([plan](../docs/plans/2026-12-sponsorship-portal.md#attribution-without-tracking)): `[[revenue]]` with `project`, `placement`, `source = "sponsor:stripe:<id>"` and `received_by = "jim"`; the processor fee as that project's expense; refunds and disputes as negative revenue plus their fee; "all apps" gifts split equally across the listed apps with remainder cents one each in name order. Every entry's postings sum to zero (ledger balance check). Add the dispute breaker: at `disputes_per_30_days` the run opens a PR turning every card seat off in `sponsor/seats.toml` and asks Jim. Add a cost requirement and evals. $0, about one session.
