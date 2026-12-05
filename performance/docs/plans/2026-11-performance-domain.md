# Plan: a performance domain

- Date: 2026-11-29
- Asked by: Jim, 2026-11-29: "Do we have a performance domain?", then "Yes" to creating one.
- Decision: [0001](../decisions/0001-performance-domain.md)
- Rules: [rules.md](../rules.md)

## 1. Where we are

- **Sites.** Page speed is covered: WEB-301 to WEB-308 in
  [web.md](../../../standards/docs/web.md#web-3xx-performance) (decision
  0028), checked by Lighthouse CI on each MR and after deploy, and by
  Core Web Vitals `metric` evals from Cloudflare Web Analytics.
- **Workers.** Twelve `wrangler.toml` files (cahokia, cookbook, pane,
  bear_down, controlled_chaos, sparkhill twice, design_system's preview,
  telemetry, tofu_state, the forge merger and the secrets broker). None has
  a CPU, latency, startup or size budget, and nothing reads how close any
  of them is to Workers Free's 10 ms CPU per request or 3 MB bundle. Past
  those, requests fail or deploys are refused.
- **Storage.** D1 and SQLite queries have no check for full table scans
  or queries in a loop.
- **Libraries.** No benchmarks. `auth_sdk` and `telemetry` sit on request
  paths.
- **Owners.** Cost owns per-day quotas (`free-tiers.sh`), operate owns
  paging, the eval engine already has `http` evals with `max_ms` and a
  planned `metric` kind. Nobody owns per-request limits or regressions.

## 2. What the domain does

1. Owns the [rules](../rules.md). They are the performance testing
   standard written on 2026-11-28 for Jim's question "How are we handling
   performance testing?" (GitHub PR 1001, parked by the suspension), moved
   here with its PERF IDs: lab load on a local Worker (PERF-1xx),
   production watched and never loaded (PERF-2xx), timed flows (PERF-3xx),
   speed under faults (PERF-4xx), games and hot code (PERF-5xx) and
   process (PERF-6xx). Its tools are [decision 0002](../decisions/0002-performance-testing.md)
   (was repo decision 0032).
2. Adds PERF-7xx for what load evals can't see: bundle size, startup,
   size-optimized builds, query plans and edge caching, in an offline
   `chores perf check`.
3. Owns WEB-3xx, whose text stays in web.md until the domain-owned docs
   move lands, then moves here with the same IDs. Lighthouse CI stays one
   setup that web and performance both read, so nothing runs twice.
4. Adds no service of its own. Its compute is the audit, the eval
   engine's runs and forge CI runners for lab load, so it needs no Worker,
   no Cron Trigger (we have 5 for the account) and no new vendor.
5. Has a `performance-reviewer` role (Jim for now) over `performance/**`
   and `standards/perf.toml`.
6. Has a performance actor (decision 0036's roster) running a new
   `perf-budget` audit, so budgets get checked against reality without
   MRs.

## 3. Options for production numbers

CI can measure sizes and query plans exactly, but CPU time and latency are
only real in production. How do we read them?

| Option | What it gives | Money | Free-tier headroom | Claude effort |
| --- | --- | --- | --- | --- |
| **A. Cloudflare GraphQL analytics (recommended)** | CPU time and wall time quantiles, errors and subrequests per Worker, which Cloudflare already records for every Worker. A `workers-analytics` source for the `metric` eval kind | $0 | One query per Worker a day: 12 now, 60 at 5x, 1,200 at 100x, far under the API's rate limits | About 1 session, plus a credential change: Account Analytics read on the usage token through Infra Mint, shared with cost tracking phase 1 |
| B. Analytics Engine from each Worker | Per-route timings we choose, written by our own code | $0 | 100,000 points a day for the account, shared with telemetry: one point per request would use it up at our Workers' combined 100,000 requests a day | About 3 sessions: code in every Worker, plus a read token |
| C. Synthetic timing only | `http` evals with `max_ms` from outside: what a user waits for | $0 | A few requests a day per endpoint | About half a session; no token |
| D. A monitoring vendor (Sentry, Grafana Cloud and similar) | Traces and dashboards | Free tiers exist, but each is a new vendor | Not checked | Needs Jim's sign-off as a new vendor; not proposed |

Recommendation, and Jim's choice (decision card, 2026-11-29: "Cloudflare analytics + timed evals"): **A and C together.** A gives CPU, which nothing else
can; C gives what users wait for, including the network and cold starts.
B stays open for a Worker that needs per-route detail later, inside the
Analytics Engine budget. Cloudflare Web Analytics keeps covering sites
(WEB-301). Workers Logs stays operate's tool for debugging, not for
budgets.

## 4. Phases

Eight issue files, listed under "Rollout" in [rules.md](../rules.md#rollout)
and in the [roadmap](../roadmap.md).

## 5. Cost at scale

Money first, then what it uses. Lab load numbers are from decision 0002.

| | Now (12 Workers, about 10 sites) | 5x | 100x |
| --- | --- | --- | --- |
| Money | $0 | $0 | $0 |
| GraphQL analytics queries a day | 12 | 60 | 1,200, under the API's 300 per 5 minutes |
| Production probe requests a day | about 15 | about 75 | 500, the hard cap (0.5% of the free 100,000) |
| Lab load runner minutes a month | about 160 | about 780 | about 15,600 |
| Perf check in MR CI | Seconds, inside the audit | Same | Only for the projects an MR changes |
| Actor runs | Claude credits only, no forge writes | Same | Same |
| Claude Code build effort | About 7 sessions over the rollout, inside the $25 a month budget | Budgets per new Worker, minutes each | Same per Worker |

The tightest limit is forge CI minutes. GitLab's included minutes are
capped, so lab load runs only for the Workers an MR changes, and the weekly
full run waits until forge CI has room. At 100x it needs runners the
forge CI design provides, or it drops to changed Workers only. Production
reads add no Workers requests.

## 6. Downsides

- **Cloudflare decides what we can see.** Option A reads Cloudflare's own
  numbers, and their names or retention could change. The evals describe
  budgets in our own terms, so a new source (our own metrics on Oxide)
  replaces it without changing a budget.
- **A credential change.** The analytics read needs a token scope Jim
  approves under decision 0010. Cost tracking phase 1 needs the same scope,
  so it is one change, not two.
- **Budgets can be wrong at first.** Existing endpoints start from a
  measured baseline (PERF-602), so the first budgets describe where we
  are, not where we should be. New ones warn for a week (PERF-603), and the
  performance actor's audits tighten them.
- **Lab load spends forge CI minutes.** See section 5; the load evals
  scope to changed Workers so the cost follows the work.
- **Another reviewer role.** Jim holds it, so it adds no taps today; it
  makes loosening a budget visible.
- **WEB-3xx lives in two folders for a while.** Its text stays in web.md
  until MR !24 lands; rules.md only links to it, so nothing is duplicated.
