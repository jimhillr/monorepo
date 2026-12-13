---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 2: tenant store"
order: 22
added: 2026-12-13
---

Add a manual workflow that runs `wrangler d1 export jimhillr-products --remote` with a short-lived read-only D1 token and then `chores tenant-export <tenant> --dump`, and keeps the tenant's `.sql` as a short-lived private artifact (it holds what people wrote, so never commit it), so moving a product out ([decision 0021](../../standards/docs/decisions/0021-tenant-scoped-product-data.md) item 5) needs no local clone. Add a runbook for the move (export, import into the new database, switch the product's `DB` binding, delete the tenant's rows from the shared one). The token goes through [iam](../../iam/AGENTS.md) approval.
