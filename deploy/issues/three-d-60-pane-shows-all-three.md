---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 60
added: 2026-12-24
---

[deploy decision 0004](../docs/decisions/0004-deploy-deliver-distribute.md) item 19. On pane's "what's live where" page show, for each target, the versions deployed, the share each takes, the delivery step and how long it has baked, and whether it is held or pinned; and for each product, every flag with its kind, stage, age and `remove_by` date. Read deliveries from the deploy records and flags from each product's `GET /v1/flags` history, never from a vendor dashboard. Done when Jim can answer "what is deployed, what is delivered, what is distributed" for any product from that one page.
