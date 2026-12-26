---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 2: product databases"
order: 22
added: 2026-12-13
---

Update the docs that still describe the shared `jimhillr-products` database and `tenant_store` from before [decision 0021](../../standards/docs/decisions/0021-tenant-scoped-product-data.md) was amended on 2026-12-13 (one D1 database per product, `product_db`): [auth_sdk decision 0002](../../auth_sdk/docs/decisions/0002-one-admin-appoints-access-levels.md) items 4 and 5, [sparkhill decision 0002](../../sparkhill/docs/decisions/0002-blue-eel-accounts-and-roles.md) item 10, the [Bogan product brief](../../bogan/docs/plans/2026-11-product-brief.md), [decision 0026](../../standards/docs/decisions/0026-project-isolation.md)'s table, and any issue file that still names `jimhillr-products` or `tenant_store` (`grep -rn jimhillr-products`). Leave dated audit reports as they are.
