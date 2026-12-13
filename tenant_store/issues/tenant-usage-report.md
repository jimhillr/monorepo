---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 2: tenant store"
order: 21
added: 2026-12-13
---

Report each tenant's use of the shared `jimhillr-products` D1 database weekly, as [decision 0021](../../standards/docs/decisions/0021-tenant-scoped-product-data.md) item 4 asks of `free-tiers.sh`, but in Rust (QUAL-404): rows written a day from the `tenant_usage` table against `d1_products_rows_written_per_day`, and bytes stored per tenant (D1 only reports the whole database, so estimate from the size of each tenant's export) against `d1_products_storage_bytes` in [limits.toml](../../standards/radar/limits.toml). Show it in the All Free Tier Usage summary and pane's costs page, and warn at 80% of either budget. Needs a read-only D1 token for the workflow, declared and approved under [iam](../../iam/AGENTS.md).
