---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "iam / Permission approvals and reviews / Phase 3: regular reviews"
order: 40
added: 2026-12-12
---

Phase 3 of [iam decision 0001](../docs/decisions/0001-iam-domain.md) ([plan section 6](../docs/plans/2026-12-permission-approvals-and-reviews.md#6-regular-permission-reviews)). Needs phases 1 and 2.

1. Add `iam/docs/review-cadence.toml` (`root` and `minting` 30 days, `credential` 60, `write` 90, `read` 180, with grace periods) and a `chores` check for it in the audit.
2. The daily cron marks reviews due on cadence, and at once on drift, a legacy group, an unapproved write or disuse for twice the cadence; logs `review-due`, `reviewed` and `review-missed`.
3. Review cards (plan section 6.3) with Still safe, Reduce (writes an issue file), Revoke now and Ask; weekly batches per level, never batching `root`.
4. Missed reviews: page Jim after the grace period, refuse widening, and at a second miss revoke only what the vendor reports unused.
5. The weekly human issues digest lists due and overdue reviews; each `settings.toml` check points to its subject's card once it has one.

Done when every subject has had one review in pane, and a drill with a review past its grace pages Jim and refuses a widening.
