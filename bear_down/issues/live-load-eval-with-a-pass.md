---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Real time / Phase 2: Live scores"
order: 22
added: 2026-12-13
---

Load the live Worker's routes behind a site pass with a real pass, so the scoreboard and odds reads themselves are timed, not only the refusal. Since 2026-12-23 every route has a `load` eval in [evals.toml](../evals.toml) (`worker = "live"`, the "live Worker under load" block), run by `mise run perf` in `bear_down/live` against `wrangler dev --local` with a seeded local D1 ([live/perf/seed.sql](../live/perf/seed.sql), a season of odds); the pass routes (`/v1/live/scoreboard.json`, `/v1/live/samples.json`, `/v1/odds/<team>.json`, `/v1/odds/<team>/<inputs>.json`, `/v1/site/odds/<team>.json`) are loaded with a made-up pass and expect 403.

What's left: a pass in the lab. `POST /v1/pass` asks Turnstile's `siteverify`, which a load run must never call (PERF-107: upstreams are local stubs). Add a loopback-only `siteverify` stub that `evals.sh perf` starts, and a way for the Worker to use it only when `JIMHILLR_PERF` is set and the URL is loopback (production never sets it; a test proves a non-loopback URL is ignored). Then add evals with a real pass: `status = [200, 429]` (a pass makes 6 calls a minute, `live/src/gate.rs`, and a client 12, `live/src/clients.rs`, so one pass at 50 a second mostly measures the 429; mint passes for several made-up clients, or say in the eval what it measures), `max_error_rate = 0`. The D1 rows budgets (`max_d1_rows_read = 2`, 3 for the site route, `max_d1_rows_written = 0`) wait on [perf-phase-2-d1-rows](../../performance/docs/issues/perf-phase-2-d1-rows.md). Never against anything Cloudflare runs ([performance rules](../../performance/docs/rules.md), PERF-201).
