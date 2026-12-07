---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Project isolation
added: 2026-12-07
---

Amend [decision 0021](../docs/decisions/0021-tenant-scoped-product-data.md) and the plans that name jimhillr-products to the jimhillr-store database of [pane decision 0002](../../pane/docs/decisions/0002-claims-api.md): one shared D1 for every project, each with a <project>_ table segment and migrations table, created by the first project's deploy rather than the infra stack. Keep the tenant column rule for generic tables products share (feedback, support).
