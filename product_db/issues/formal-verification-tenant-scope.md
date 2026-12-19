---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Formal verification / Phase 2: 5% of every risk-critical crate"
order: 70
added: 2026-12-19
---

Prove tenant scoping in `product_db` ([formal-verification.md](../../standards/docs/formal-verification.md) FV-002, FV-003): at least 4 of its 74 non-test functions on Kani harnesses in `src/verification.rs`, with the `kani` check-cfg in `Cargo.toml`. The property: every statement `Select`, `Insert` and `Update` build names only its own table and columns, and every value goes in as a bound parameter, never into the SQL text, for any column name and value the caller passes ([decision 0021](../../standards/docs/decisions/0021-tenant-scoped-product-data.md)). Use a fixed small `Table` and symbolic values and filters, and keep each harness under 2 minutes.
