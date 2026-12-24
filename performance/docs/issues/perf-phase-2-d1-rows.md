---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "performance / Phase 2: D1 rows and subrequests"
order: 20
added: 2026-11-28
---

Add a small shared Rust helper for our workers-rs Workers that sums rows_read and rows_written from D1 result metadata and counts fetch subrequests per request, and returns them as Server-Timing (d1 and sub) only when the local-only JIMHILLR_PERF variable is set (PERF-105, PERF-107 in [rules.md](../rules.md)). Teach the load eval max_d1_rows_read, max_d1_rows_written and max_subrequests, read from one probe request. `evals.sh perf` already seeds the local D1 from perf/seed.sql (PERF-106), sets JIMHILLR_PERF and runs the load evals (tofu_state has them): add the probe and budgets there, and adopt the helper in tofu_state, telemetry (status 200 or 429 for its rate limiter) and pane, with local stubs for every upstream (`evals stub`). Also budget the D1 rows of `bear_down/live`'s `*-with-a-pass-under-load` evals: `max_d1_rows_read = 2` for the odds routes, 3 for the site route, and `max_d1_rows_written = 0`.
