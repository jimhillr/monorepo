# Performance rules

What every jimhillr service and site must do to stay fast and inside the
free plans' per-request limits. Each rule has a stable ID so checks,
reviews, evals and issue files can cite it, and names its **enforcer**:

- **Perf check**: `chores perf check`, an offline Rust check in
  `mise run //:audit` and MR CI (roadmap phase 1).
- **Eval**: an `http` eval with `max_ms` or a `metric` eval in the
  project's `evals.toml` ([evals.md](../../standards/docs/evals.md)), run
  after each deploy and daily in the `observe` stage. Evals report; a red
  one becomes an issue file through eval triage.
- **Lighthouse**: Lighthouse CI, shared with the web standard
  ([web.md](../../standards/docs/web.md#lighthouse-ci)).
- **Review**: the `performance-reviewer` (Jim for now) and the
  performance actor's `perf-budget` audits.

Until a check lands ([roadmap](roadmap.md)), review enforces its rule.

## What this domain owns, and what it doesn't

| Concern | Owner |
| --- | --- |
| Per-request limits: CPU, memory, startup, bundle size, subrequests | **performance** (this page) |
| Latency, cold starts, page speed (WEB-3xx), query counts per request | **performance** |
| Regressions: a change that makes any of these worse | **performance** |
| Per-day and per-month quotas (requests a day, KV writes, D1 rows, CI minutes) | cost ([free-tiers.md](../../standards/docs/free-tiers.md)) |
| Search, agent readiness (WEB-1xx, WEB-2xx) and the Lighthouse CI setup | web ([web.md](../../standards/docs/web.md)) |
| Alerts and paging when a service is down or failing | operate |
| Whether a requirement is met | requirements ([evals.md](../../standards/docs/evals.md)) |

A Worker that goes over its CPU limit fails the request, so a CPU budget
breach is also an availability problem. Performance sets the budget and
the check; operate pages only when requests actually fail.

## Summary

| ID | Rule | Enforcer |
| --- | --- | --- |
| PERF-001 | Every deployed service and site lists its budgets in `docs/performance.toml` | Perf check |
| PERF-002 | Budgets only get tighter, or the MR says why | Perf check, review |
| PERF-101 | Worker CPU at most 5 ms per request at p99 | Eval (`workers-analytics`) |
| PERF-102 | Worker bundle at most 1 MB compressed | Perf check |
| PERF-103 | Worker startup at most half the platform's limit | Perf check |
| PERF-104 | At most 25 subrequests per request | Review, eval |
| PERF-105 | Rust Workers build for size | Review (as WEB-307) |
| PERF-201 | Server time at most 200 ms at p95 for reads, 1 s for writes | Eval (`workers-analytics`) |
| PERF-202 | Answer from outside within each endpoint's `max_ms` | Eval (`http`) |
| PERF-203 | The first request after idle meets its cold budget | Eval (`http`) |
| PERF-204 | At most 5 storage queries per request, each using an index | Perf check, review |
| PERF-205 | Cache what can be cached at Cloudflare's edge | Review, Lighthouse (`cache-insight`) |
| PERF-301 | CI checks only deterministic measures, never wall-clock time | Review |
| PERF-302 | A measured value worse than its baseline fails the MR | Perf check |
| PERF-303 | Libraries on a hot path keep a benchmark | Review |
| PERF-401 | Red performance evals become issue files | Eval triage |
| WEB-301 to WEB-308 | Page speed for sites: Core Web Vitals, Lighthouse score, lab and size budgets, caching, first paint, size-optimized builds, no blocking third parties | As in [web.md](../../standards/docs/web.md#web-3xx-performance) |

## PERF-0xx: budgets

- **PERF-001: every deployed service and site lists its budgets.** Each
  project that deploys a Worker, a Pages Function or a site has
  `docs/performance.toml` next to its `docs/cost.toml`, with one
  `[[budget]]` per Worker or site: its name, its endpoints that matter
  (path, `read` or `write`, `max_ms`), and any value that differs from the
  defaults on this page, with the reason. The perf check fails a project
  that deploys and has none, the same way `cost check` works.
- **PERF-002: budgets only get tighter.** Loosening a budget changes
  `docs/performance.toml`, which puts the MR in the performance review
  domain, and the MR says why in `## Details`. Agents never loosen a
  budget to get a change through.

## PERF-1xx: Workers

Workers Free gives each request 10 ms of CPU and a 3 MB compressed script
(`standards/radar/limits.toml`). Our budgets keep half of each in reserve,
so growth and slow days don't turn into failed requests.

- **PERF-101: CPU at most 5 ms per request at p99.** Measured from
  Cloudflare's own Workers analytics (the `workers-analytics` metric
  source, roadmap phase 2) over 7 days. Waiting on `fetch`, KV or D1 is
  not CPU time; parsing, rendering, hashing and crypto are. Move heavy work
  out of the request: precompute at build time, or hand it to a Queue or
  Workflow step.
- **PERF-102: bundle at most 1 MB compressed.** The upload size wrangler
  reports for the Worker, wasm included. Measured by the perf check from
  `wrangler deploy --dry-run --outdir` in the project's `build` task.
- **PERF-103: startup at most half the platform's limit.** The startup
  time wrangler reports when it uploads a version. Global setup (parsing
  config, building routers, decoding embedded data) runs at startup and
  counts here; keep it lazy.
- **PERF-104: at most 25 subrequests per request** (Free allows 50). A
  loop that fetches once per item is the usual cause; batch it.
- **PERF-105: Rust Workers build for size.** The same release profile as
  WEB-307 (`opt-level = "z"` or `"s"`, `lto`, one codegen unit,
  `panic = "abort"`, `strip`) and `wasm-opt`, which also cuts startup.

## PERF-2xx: latency

- **PERF-201: server time at most 200 ms at p95 for reads and 1 s for
  writes**, from Cloudflare's Workers analytics (wall time inside the
  Worker), over 7 days, per Worker. A Worker whose writes go through the
  forge gate (the management apps) budgets the gate's time separately in
  its `performance.toml`.
- **PERF-202: answer from outside within `max_ms`.** Each endpoint in
  `performance.toml` has an `http` eval with `max_ms` (default 800 ms,
  body included) run after deploy and daily. It measures what a user
  waits for, including the network, so its budget is looser than
  PERF-201's.
- **PERF-203: the first request after idle meets its cold budget.** The
  daily `observe` run is the first request in hours, so the same eval
  with `cold_max_ms` (default 1.5 s) catches slow cold starts.
- **PERF-204: at most 5 storage queries per request, each using an
  index.** For D1 and SQLite, the perf check runs `EXPLAIN QUERY PLAN` on
  every query in the project's code against its migrations and fails a
  full table `SCAN` (a table under 1,000 rows may say so in
  `performance.toml`). Reading in a loop is the usual cause of too many
  queries; join or batch instead.
- **PERF-205: cache what can be cached at the edge.** Public responses
  that are the same for everyone carry `Cache-Control` so Cloudflare's
  cache serves them, and use the Cache API inside a Worker where a page is
  built per request but changes rarely. Signed-in responses are
  `private`. Static sites follow WEB-305.

## PERF-3xx: regressions

- **PERF-301: CI checks only deterministic measures.** Shared forge
  runners vary too much for wall-clock timings to gate a merge, so MR CI
  checks sizes, startup as wrangler reports it, query counts and plans,
  and (where a library has one) instruction counts. Timings are measured
  in production by evals, where they are real.
- **PERF-302: worse than its baseline fails the MR.** `performance.toml`
  holds each measured value's baseline. The perf check fails an MR that
  makes one more than 5% worse without updating the baseline, and an MR
  that updates it is in the performance review domain (PERF-002). Like the
  quality ratchet (decision 0015), baselines only move down on their own.
- **PERF-303: libraries on a hot path keep a benchmark.** A shared-plane
  library that a service calls on every request (`auth_sdk`'s token
  checks, `telemetry`'s ingest) keeps a `cargo bench` benchmark of that
  path, run by the performance actor, not in CI (PERF-301).

## PERF-4xx: process

- **PERF-401: red performance evals become issue files.** Like every eval
  (evals.md, "Continuous improvement"), a red PERF eval becomes a `FIX`
  issue file in its project's issues folder, and the normal agent loop
  works it. The performance actor's audits add `TODO`s for budgets that
  are missing or wrong.

## Sites: WEB-3xx

Page speed for sites (WEB-301 to WEB-308) is owned by this domain but its
text stays in [web.md](../../standards/docs/web.md#web-3xx-performance)
for now, so the web standard reads in one place while its checks still
cite it there. It moves to this page, with the same IDs, once the
domain-owned docs move (GitLab MR !24) lands
([issue](issues/performance-phase-1-move-web-3xx.md)).
