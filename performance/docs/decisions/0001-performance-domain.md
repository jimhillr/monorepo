# 0001. A performance domain

- Status: Proposed
- Date: 2026-11-29
- Deciders: Jim
- Asked by: Jim, 2026-11-29: "Do we have a performance domain?", then "Yes" to creating one.
- Number: project-local, like secrets/docs/decisions.
- Related: [decision 0002](0002-performance-testing.md) (the testing tools, written as repo decision 0032 on 2026-11-28 and moved here); repo decisions 0015 (quality ratchet), 0028 (web checks), 0036 (agent actors); the eval engine plan (`metric` evals); cost tracking phase 1 (the analytics read scope).

## Context

Page speed for sites has rules and checks (WEB-3xx in web.md, Lighthouse CI). On 2026-11-28 Jim asked how we handle performance testing, and a performance testing standard and decision 0032 were written (GitHub PR 1001), but the GitHub suspension parked them before they merged. Nothing owned backend speed: twelve Workers run on Workers Free, where more than 10 ms of CPU fails the request and a bundle over 3 MB won't deploy, and none has a budget or a check. The [plan](../plans/2026-11-performance-domain.md) has the full picture.

## Decision

1. **A new dev-plane tooling project, `performance/`, owns performance** for every service and site: budgets, how they are tested and measured, and regressions. It runs no service of its own.
2. **One set of rules.** The parked performance standard becomes this domain's [rules.md](../rules.md), keeping its PERF IDs (PERF-1xx to PERF-6xx), and decision 0032 becomes performance decision [0002](0002-performance-testing.md). This domain adds PERF-7xx for what load evals can't see: Worker bundle size, startup, size-optimized builds, query plans and edge caching, checked offline by `chores perf check`.
3. **It owns WEB-3xx.** The text stays in web.md until the domain-owned docs move (GitLab MR !24) lands, then moves to rules.md with the same IDs. Lighthouse CI stays one shared setup.
4. **Budgets are evals tied to requirements** (PERF-601), in each project's `evals.toml`, and only tighten unless an MR says why (PERF-602). Exceptions to the PERF-7xx defaults go in `standards/perf.toml`.
5. **Production numbers come from Cloudflare's GraphQL analytics and timed `http` evals** (PERF-202 to PERF-205). Jim chose this on a decision card, 2026-11-29 14:57 UTC: "Cloudflare analytics + timed evals". Production is never load tested (PERF-201).
6. **A `performance-reviewer` role** over `performance/**` and `standards/perf.toml`, held by Jim, in `standards/reviewers.toml`.
7. **A performance actor** runs the `perf-budget` audit (decision 0036), and red performance evals become issue files like every other eval (PERF-604).
8. **Clear edges.** Cost keeps per-day quotas, operate keeps paging, web keeps search and agent readiness.

## Consequences

- standards/docs/performance.md and repo decision 0032 never land in `standards/`. Their content is here, and the parked branch is superseded by this one.
- The Account Analytics read scope is added once, for both this domain and cost tracking phase 1, as a credential change Jim approves.
- Lab load evals run on forge CI runners. Decision 0002 costed them on GitHub's free public-repo minutes. CI now runs on GitLab, whose minutes are capped, so phase 1 runs load evals only for the Workers an MR changes, and the weekly full run waits until forge CI has room for it.

## Cost at scale

$0 a month now, at 5x and at 100x. It adds no Worker, Cron Trigger, vendor or Workers request. Production reads are one GraphQL query per Worker a day (12 now, 1,200 at 100x), and probes are capped at 500 requests a day across the account. Lab load uses about 160 runner minutes a month now, 780 at 5x and 15,600 at 100x, which must fit the forge's included minutes ([plan section 5](../plans/2026-11-performance-domain.md#5-cost-at-scale)). About 7 Claude Code sessions over the rollout, inside the $25 a month budget.

## Downsides

See [plan section 6](../plans/2026-11-performance-domain.md#6-downsides). The main ones: production numbers depend on what Cloudflare reports, the analytics read is a credential change, and lab load spends forge CI minutes.
