---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-14
---

Fold Cookbook's management app into Cookbook itself, as [standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md) item 7 sets out and Blue Eel does first (`sparkhill/issues/blue-eel-one-app-*`): move each role's pages into the app behind the Worker's authorization, adopt in-app admin ([auth_sdk decision 0006](../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md)) as it moves, keep tokens in memory, set one Content Security Policy, check the bundle budget, then retire `manage.cookbook` under the resources rules with Jim's approval. Start after Blue Eel's phase 3 shows the pattern.
