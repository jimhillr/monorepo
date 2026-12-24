---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 140
added: 2026-12-24
---

Distribute, part 4 of [deploy decision 0004](../../deploy/docs/decisions/0004-deploy-deliver-distribute.md), item 16. Give the flags library an `experiment` kind: named arms assigned by the `percent` hash, one metric, an end date, and an exposure record written only for people who consented (`design_system_dioxus::consent_given`). An app marked analytics-free (Blue Eel, SPRK-006) can't declare one; the audit refuses it. Ending an experiment needs a written outcome, ship an arm or drop it, in the product's docs. Move Bear Down's hand-built A/B test (`bear_down/web/tests/arms.spec.ts`) onto it. Done when Bear Down's test runs on the library and its old arm code is gone.
