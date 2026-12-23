# 0004. A Scale page: each product's users, cost now and cost at more users

- Status: Proposed (needs Jim's approval on the PR)
- Decided by: Jim (asked for the page, 2026-12-23; this record needs his approval)
- Date: 2026-12-23
- Asked by: Jim
- Builds on: [cost 0004](../../../cost/docs/decisions/0004-per-user-cost-estimates.md)
  (estimate cost from users and per-user traffic), the Money page
  ([PANE-010](../requirements.md#pane-010-each-projects-revenue-and-cost-is-shown-by-month),
  [PANE-013](../requirements.md#pane-013-project-money-adds-up-to-the-totals))
- Requirement: [PANE-016](../requirements.md#pane-016-each-products-users-and-cost-at-scale-are-shown)

## Context

Jim, 2026-12-23:

> It has become increasingly important that pane makes our cost strategy
> visible. We had some todos to evaluate costs for every service at
> different user loads. We need a page in pane that shows each product's
> user traffic, cost, and estimate cost at different user levels.

Cost decision 0004 designed the estimate (a traffic profile per service,
prices in the repo, users per product at Now, 5x and 100x) but none of
its five phases had been built, so no estimate existed anywhere to show.
The Money page already shows each project's actual money a month. Nothing
measures how many people use each product.

## Decision

1. **A Scale page at `/scale`**, next to Money in the nav, with one row
   per product in `preview` or `live`: measured users a month, what it
   cost this month (the Money page's own plus shared cost, so the two
   pages never disagree), and its estimated cost a month at each level in
   `cost/pricing/scales.toml`. Below it: per level, the total, each
   vendor's plan and charge, and what gives first; each product's
   per-user traffic profile; the products not counted yet; and the price
   files with when each was checked.
2. **The estimate is cost decision 0004's, in `cost_model`.** This PR
   builds that decision's core: `[traffic]` in `docs/cost.toml`,
   `cost/pricing/` (scales, the default profile, Cloudflare's and Auth0's
   prices, re-checked 2026-12-23) and `cost_model::estimate`, pure and in
   whole cents with every charge split back to services by largest
   remainder. `pane_snapshot` runs it at build time like every other
   page, so the page reads only the repo (files before databases) and the
   `cost` CLI's coming `estimate` command will print the same numbers.
3. **Levels are 1,000, 5,000, 25,000 and 100,000 users per product.**
   Now, 5x and 100x are cost 0004's; 25x is added because that is where
   Auth0's free 25,000 monthly users run out at the default 30% signed in.
4. **What gives first** is a hard limit already passed (a plan with no
   price past it, such as Auth0 Free: "past free with no price", never a
   guessed price), else the metric closest to what its plan includes.
5. **Users say "Not measured" until measured.** Every product uses the
   default profile and is marked so until it declares its own
   (cost/issues/per-user-estimates-phase-3-declare-profiles.md), and
   measured monthly users and traffic arrive through
   [the measured-traffic to-do](../../issues/scale-page-measured-traffic.md).
   The page never shows a guess as a measurement.

## Options

| Option | Money a month | Claude Code effort | Fits Jim's ask? |
| --- | --- | --- | --- |
| **A. Scale page from the snapshot, estimate in `cost_model` (recommended)** | $0 | This PR, then about 3 small PRs (profiles, measured traffic, API route) | Yes; users fill in when measured |
| B. A section on the Money page | $0 | Same | Partly: the Money page is already long, and Jim asked for a page |
| C. Wait for measured traffic before building anything | $0 | Same, later | No: nothing to show for weeks, and estimates need no traffic |
| D. Compute in the Worker from live analytics on each view | $0 to start | About 2 sessions more | No: Workers requests and an analytics token on every view, and the estimate still needs the repo's prices |

## Cost at scale

The page is part of the snapshot pane already builds at release: no new
Worker route, request or storage. Its numbers, the suite's estimated bill
(every live and preview product on the default profile, 2026-12-23):

| Scale | Users per product | Money a month (the page itself) | What the page estimates for the suite | Tightest limit | Claude Code effort |
| --- | --- | --- | --- | --- | --- |
| Now | 1,000 | $0 | $5.00 (the Workers Paid fee) | R2 storage, 50% of the included 10 GB | This PR |
| 5x | 5,000 | $0 | $5.23 | Auth0 monthly users, 30% of the free 25,000 | Minutes per new product (a `[traffic]` table) |
| 100x | 100,000 | $0 | $24.25 on Cloudflare, over its $10 budget, and Auth0 past free with no price | Auth0 monthly users, 150,000 of 25,000 | Same |

## Downsides

- **Every number is a guess today.** No product declares a profile and
  nothing measures users, so all five products cost the same. The page
  says so on every row until the to-dos land.
- **Shared-plane services aren't priced yet.** Telemetry, sponsor and the
  sign-in emails have no `[traffic]`; they appear in the estimate once
  they declare one (`driver = "suite"`).
- **Overlap is ignored.** Someone using three products counts three times
  toward Auth0, which overstates cost (the safe side), as in cost 0004.
- **Prices drift.** Each price file has `checked`; the 180-day staleness
  warning for them is still a phase 1 to-do.
