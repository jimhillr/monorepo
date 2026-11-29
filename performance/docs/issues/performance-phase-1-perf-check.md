---
kind: todo
priority: priority
tags: [agent-generated]
epic: "performance / Phase 1: budgets and the offline check"
order: 10
added: 2026-11-29
---

Add `chores perf check` to `mise run //:audit`, scoped to the projects an MR changes: every deploying project has `docs/performance.toml` (PERF-001), bundle size and startup within budget and baseline (PERF-102, PERF-103, PERF-302), and `EXPLAIN QUERY PLAN` with no full table `SCAN` for each D1 or SQLite query against the project's migrations (PERF-204). Rust only, with tests. Rules: [rules.md](../rules.md).
