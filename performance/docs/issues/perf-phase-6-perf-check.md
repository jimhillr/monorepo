---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "performance / Phase 6: Worker size and query checks"
order: 60
added: 2026-11-29
---

Add `chores perf check` to `mise run //:audit`, scoped to the projects an MR changes, for the checks load evals can't make: Worker bundle size from `wrangler deploy --dry-run --outdir` (PERF-701), startup time as wrangler reports it (PERF-702), and `EXPLAIN QUERY PLAN` with no full table `SCAN` for each D1 or SQLite query against the project's migrations (PERF-704), with exceptions in standards/perf.toml. Rust only, with tests. Rules: [rules.md](../rules.md#perf-7xx-workers-that-fit-the-platform).
