---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Runway bar / Phase 1: health crate"
order: 10
added: 2026-12-13
---

Add the dependency-free `design_system_health` crate in `design_system/health/`: the `Level` enum (`good`, `watch`, `critical`, `unknown`), the money and capacity thresholds (`low_months`, 70% and 90% projected), the modes (normal, conserve, shed) and the `essential`/`standard`/`optional` classes, a parser for `health.json` (unknown fields and levels read as `unknown`; a file older than 3 days is `unknown`), the `x-jimhillr-health` header name, and helpers that build the 503 and 429 answers with `Retry-After` and the shared body (field names from the 402 body in `pay402`, cost 0001; mirror them here until `pay402` exists, then reuse its type). Unit tests for every threshold edge. It must build for `wasm32-unknown-unknown` and with every Dioxus version we pin. [Decision 0004](../docs/decisions/0004-runway-bar-and-graceful-degradation.md) points 1, 5, 6 and 10, [plan](../docs/plans/2026-12-runway-bar-and-degradation.md), [rules](../docs/degradation.md).
