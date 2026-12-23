---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Real time / Phase 2: Live scores"
order: 22
added: 2026-12-13
---

Give the live Worker's routes (`/live/scoreboard.json`, `/v1/live/scoreboard.json`, `/v1/odds/<team>.json`, `/v1/odds/<team>/<inputs>.json`, `/v1/site/odds/<team>.json`, the health endpoints, `/version.json`, and `/v1/pass`) `load` evals with oha against `wrangler dev --local --var SOURCE:fixture` with a seeded local D1 (`bear_down_odds` / `bear_down_odds_current` / `bear_down_odds_provisional`, `max_d1_rows_read = 2`, 3 for the site route, `max_d1_rows_written = 0`) ([performance rules](../../performance/docs/rules.md), PERF-101 to PERF-106; never against anything Cloudflare runs, PERF-201). The `load` eval kind and the shared `perf` task exist ([evals.md](../../standards/docs/evals.md#kinds); `tofu_state/evals.toml` is the example): add `"github:hatoo/oha"` to `bear_down/live/mise.toml` [tools], set `worker = "live"` on each eval, put the fixture var and any lab secrets in `PERF_VARS`, and seed `bear_down/live/perf/seed.sql`. The D1 rows budgets wait on [perf-phase-2-d1-rows](../../performance/docs/issues/perf-phase-2-d1-rows.md). Budget to start from: the page polls every 10 to 30 seconds while a game is on, so 50 requests a second is about 1,000 fans; set `p95_ms`/`p99_ms` from the first run and `max_error_rate = 0` with `status = [200, 429]` for the daily cap.
