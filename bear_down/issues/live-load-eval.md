---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Real time / Phase 2: Live scores"
order: 22
added: 2026-12-13
---

Give the live Worker's routes (`/live/scoreboard.json`, the health endpoints, `/version.json`, the site pass routes once they land, and `/v1/record/entries.jsonl` against the local D1 with a few hundred recorded builds) `load` evals with oha against `wrangler dev --local --var SOURCE:fixture` ([performance rules](../../performance/docs/rules.md), PERF-101 to PERF-104; never against anything Cloudflare runs, PERF-201). Blocked on the `load` eval kind and the shared `perf` task, which do not exist yet: [perf-phase-1-load-eval](../../performance/docs/rules.md#rollout) in the performance domain builds them. Budget to start from: the page polls every 10 to 30 seconds while a game is on, so 50 requests a second is about 1,000 fans; set `p95_ms`/`p99_ms` from the first run and `max_error_rate = 0` with `status = [200, 429]` for the daily cap.
