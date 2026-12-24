---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 35
added: 2026-12-24
---

[deploy decision 0004](../docs/decisions/0004-deploy-deliver-distribute.md) item 30, [ZDD-008, ZDD-010 and ZDD-011](../docs/zero-downtime.md), after the delivery policy ([to-do](three-d-30-delivery-policy-and-hold.md)) and the migration runner ([to-do](three-d-15-migrations-roll-back.md)). A remove or purge migration declares `finishes = "NNNN"` and, when one applies, the flag. `chores delivery contract-ready` answers yes only when a version holding the add, and no older one, has had 100% of the target's traffic for the soak time (7 days, or the target's `delivery.toml`), the flag has been at `everyone` or gone from the code that long, and nothing in `main` uses what is dropped; for a purge, 30 days since the remove was delivered. It reads the deploy records and the product's flag history, never a PR description or a person's say-so. Run it as a merge check and again in CD right before the migration applies, where CD first records a point-in-time bookmark. The only way past it is a break-glass with Jim's approval on record. Done when a remove opened one day after its add is refused at merge, and one that passed at merge is refused at deploy after a shift back.
