---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 20
added: 2026-12-29
---

Prove pay's musts in a live product ([requirements](../docs/requirements.md)). Only PAY-001 has a production eval: Bear Down's live Worker refusing a request with no site pass. EVL-004 warns about PAY-002 to PAY-006, which have only `ci` evals. No live check that exists today touches them, so none was named.

What would ([evals decision 0001](../../evals/docs/decisions/0001-what-counts-as-production.md)):

- **PAY-002: a [Rust live test](../../standards/docs/evals.md#after-deploy) of Bear Down's API** that sends a made-up pass, a changed one and one for another API, and expects a 403 for each. It can't show that a real pass fails at another address or after 12 hours, because getting one needs a person's browser: that half stays proven in `ci`, and the eval's description must say so.
- **PAY-004 and PAY-005: one test-mode payment a day** through the sponsor portal's own code, read back settled with its amount, app and link. It needs Stripe's test key where the check runs, so it waits for [the portal's own requirements](../../sponsor/issues/requirements-and-evals.md).
- **PAY-003 and PAY-006: "never" promises.** A daily look through a live Worker's own log lines for a key or an address would show each true for that day.

PAY-007 has load evals on a local Worker, which never count as production, and loading the live one is forbidden (PERF-201). PAY-010 waits for the second vendor. Part of the [evals roadmap](../../evals/docs/roadmap.md).
