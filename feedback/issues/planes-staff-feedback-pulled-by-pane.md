---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Change the [user feedback plan](../../standards/docs/plans/2026-11-user-feedback.md) (decision 0020 item 7, Phases 8 and 9) so staff-mode feedback (product owner ratings, engineering pins) is posted to the product's own endpoint and tenant tables, and pane pulls it with the read-only access Phase 9 already plans, instead of product pages posting to pane's feedback routes. Product code calling pane is a dev-plane call (planes rule 4) and would add pane's origin to every product's `connect-src`. Update `user-feedback-phase-8-staff-modes.md` and `user-feedback-phase-8-review-extension.md`. Found by the [planes actor](../../standards/docs/audits/2026-11-29-planes-decision-drift.md#3-staff-feedback-in-product-pages-posts-to-pane).
