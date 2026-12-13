---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 2: product databases"
order: 21
added: 2026-12-13
---

Report each product's D1 writes weekly, as [decision 0021](../../standards/docs/decisions/0021-tenant-scoped-product-data.md) item 4 asks, in Rust (QUAL-404) rather than `free-tiers.sh`: rows written a day from each product database's `product_db_usage` table against `d1_product_rows_written_per_day` in [limits.toml](../../standards/radar/limits.toml), and each database's size against D1's 500 MB. Show it in the All Free Tier Usage summary and pane's costs page, and warn at 80%. Needs a read-only D1 token for the workflow, declared and approved under [iam](../../iam/AGENTS.md).
