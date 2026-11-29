---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "performance / Phase 2: production numbers"
order: 0
added: 2026-11-29
---

Add a `workers-analytics` source to the eval engine's `metric` kind (issues/eval-engine-phase-3-metric-eval.md): CPU time p99 and wall time p95 per Worker over a window, from Cloudflare's GraphQL analytics API, for PERF-101 and PERF-201. The read needs Account Analytics read on the usage token, added through Infra Mint as a credential change shared with issues/cost-tracking-phase-1-daily-usage.md. Plan option A: [plan section 3](../plans/2026-11-performance-domain.md#3-options-for-production-numbers).
