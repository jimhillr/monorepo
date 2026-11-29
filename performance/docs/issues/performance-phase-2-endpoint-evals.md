---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "performance / Phase 2: production numbers"
order: 10
added: 2026-11-29
---

Give `http` evals a `cold_max_ms` checked only on the daily `observe` run (PERF-203), and add an `http` eval with `max_ms` for every endpoint listed in each project's `docs/performance.toml` (PERF-202), each tied to a requirement. Plan option C: [plan section 3](../plans/2026-11-performance-domain.md#3-options-for-production-numbers).
