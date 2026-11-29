---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "performance / Phase 3: benchmarks and trends"
order: 0
added: 2026-11-29
---

Add a `cargo bench` benchmark of the request path to each shared-plane library a service calls on every request (`auth_sdk` token checks, `telemetry` ingest), PERF-303. Run by the performance actor, not in MR CI (PERF-301).
