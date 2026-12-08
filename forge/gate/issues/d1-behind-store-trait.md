---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

The gate calls the D1 binding inline in [src/glue.rs](../src/glue.rs) (`self.env.d1("DB")` for the write budget, stops and verdicts). Move those queries behind a store trait with a D1 adapter, as tofu_state already does with `backend::Store` and `D1Store`, so the logic is tested natively against rusqlite and the database can change vendor by swapping one adapter ([vendor register](../../../reliability/docs/vendors.md) row 4, [reliability issue](../../../reliability/issues/sqlite-store-port.md)).
