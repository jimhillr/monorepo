---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Architecture / Phase 2: Many lockers"
order: 35
added: 2026-12-08
---

Build the query store port and exposure levels 1 to 3 from [decision 0004](../docs/decisions/0004-queries-and-exposure-levels.md) and [section 11 of the plan](../docs/plans/2026-12-architecture.md#11-queries-and-performance): a SQLite-style store behind the [SQLite store port](../../reliability/issues/sqlite-store-port.md), per-definition highest level and index notes, the per-store screen that lists what the store sees, and a conformance suite that finds nothing in a store above its level. Start with a query store on the person's own machine. Evals for LUGG-108. Waits until Jim clears it: only phases 0 and 1 are off hold (Jim, 2026-12-08).
