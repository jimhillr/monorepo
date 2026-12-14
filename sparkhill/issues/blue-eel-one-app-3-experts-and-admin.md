---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel one app / Phase 3: experts and admin"
order: 30
added: 2026-12-14
---

Fold the management app's expert and admin pages (Experts, People and access, Feedback, Learners shared with an expert) into Blue Eel, each shown only to a signed-in adult who holds the role and checked by the Worker as today ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md) items 1 to 5, [auth_sdk decision 0006](../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md)). An expert or admin signs in from Settings the same way a guardian does; their token stays in memory. Measure the compressed bundle before and after: if the adults' pages pass 20% of it, split them into a lazy second bundle on the same host (item 5). Grant approvals ([rights phase 3](blue-eel-rights-3-grants.md)) and the Data page ([rights phase 2](blue-eel-rights-2-data-rights.md)) are built in guardian mode, not here.
