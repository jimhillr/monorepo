# 0001. A performance domain

- Status: Proposed
- Date: 2026-11-29
- Deciders: Jim
- Asked by: Jim, 2026-11-29: "Do we have a performance domain?", then "Yes" to creating one.
- Number: project-local, like secrets/docs/decisions.
- Related: repo decisions 0015 (quality ratchet), 0028 (web checks), 0036 (agent actors); the eval engine plan (`metric` evals); cost tracking phase 1 (the analytics read scope).

## Context

Page speed for sites has rules and checks (WEB-3xx in web.md, Lighthouse CI). Nothing owns backend performance: twelve Workers run on Workers Free, where more than 10 ms of CPU fails the request and a bundle over 3 MB won't deploy, and none has a budget or a check. Storage queries, cold starts and the shared libraries on request paths have none either. The [plan](../plans/2026-11-performance-domain.md) has the full picture.

## Decision

1. **A new dev-plane tooling project, `performance/`, owns performance** for every service and site: budgets, how they are measured, and regressions. Its rules are [rules.md](../rules.md) (PERF IDs). It runs no service of its own.
2. **It owns WEB-3xx.** The text stays in web.md until the domain-owned docs move (GitLab MR !24) lands, then moves to rules.md with the same IDs. Lighthouse CI stays one shared setup.
3. **Budgets live with their project** in `docs/performance.toml`, beside `docs/cost.toml`, with defaults on rules.md that keep half of every Workers Free limit in reserve. They only get tighter unless an MR says why.
4. **CI checks only what it can measure exactly** (sizes, startup as wrangler reports it, query plans, instruction counts) in `chores perf check`. Timings are measured in production by evals.
5. **Production numbers come from Cloudflare's GraphQL analytics and synthetic `http` evals** (plan options A and C; Jim chose this on a decision card, 2026-11-29 14:57 UTC: "Cloudflare analytics + timed evals"): a `workers-analytics` source for the eval engine's `metric` kind, and `max_ms` and `cold_max_ms` on `http` evals.
6. **A `performance-reviewer` role** over `performance/**` and `**/performance.toml`, held by Jim, in `standards/reviewers.toml`.
7. **A performance actor** runs the `perf-budget` audit (decision 0036), and red performance evals become issue files like every other eval.
8. **Clear edges.** Cost keeps per-day quotas, operate keeps paging, web keeps search and agent readiness.

## Consequences

- Every deploying project gets a `docs/performance.toml` in phase 1, and the perf check fails one without it.
- The Account Analytics read scope is added once, for both this domain and cost tracking phase 1, as a credential change Jim approves.
- web.md's WEB-3xx section says this domain owns it.

## Cost at scale

$0 a month now, at 5x and at 100x. It adds no Worker, Cron Trigger, vendor or Workers request; one GraphQL query per Worker a day (12 now, 1,200 at 100x) and a few `http` evals per endpoint. About 5 Claude Code sessions over phases 1 to 3. The table is in [plan section 5](../plans/2026-11-performance-domain.md#5-cost-at-scale).

## Downsides

See [plan section 6](../plans/2026-11-performance-domain.md#6-downsides). The main ones: production numbers depend on what Cloudflare reports, and the analytics read is a credential change.
