# cost 0004. Estimate cost from users and per-user traffic

- Status: Proposed
- Decided by: Jim (on merging the pull request that adds this record)
- Date: 2026-12-12
- Asked by: Jim (project thread, 2026-12-12: "So we currently give cost
  estimates based on number of services, but that isn't very useful since
  we don't have users. I think we should design a better way to estimate
  our future cost based on users and average estimated user traffic. Each
  service should somehow estimate a users traffic and then we can estimate
  cost for each service and roll that up. For new services or future
  service additions we can use some average.")
- Plan: [Per-user cost estimates](../plans/2026-12-per-user-cost-estimates.md)
- Changes: "Cost at scale" in [cost.md](../cost.md#cost-at-scale-plans-and-decisions)
  (Jim, 2026-11-28), which scales by the number of projects

## Context

Every plan and decision has a `## Cost at scale` table at Now, 5x and
100x **the projects** (27 then, 36 now). That answers "what if we had
more folders", not "what if people used the apps". With almost no users
today, every product's usage in its `docs/cost.toml` is near zero, so
nearly every table says $0 at all three scales, and the free limit that
would really give first (Workers requests a day, Auth0's 25,000 monthly
active users, D1 rows read) never shows up. The estimate is written by
hand in each plan, so two plans can't be added together either.

What drives our bill is traffic, and traffic comes from people: a fan
opening Bear Down on game day, a child tracing a letter in Blue Eel, a
cook planning a week. Products are separate companies (decision 0021),
so each has its own users; shared-plane services (the sponsorship
portal, telemetry, Auth0) see everyone; dev-plane tools (pane, the gate,
`chores`) see only Jim and agents.

## Decision

1. **Scales are users, not projects.** Now, 5x and 100x keep their names,
   so PR-001 and `chores pr-body` keep working, but they now multiply
   **monthly active users (MAU) per product**, from a planning baseline:
   - **Now:** 1,000 MAU per product that is `preview` or `live`. Actual
     users are near zero today, and an estimate at zero says nothing, so
     Now is "a modest launch", not today's count.
   - **5x:** 5,000 MAU per product.
   - **100x:** 100,000 MAU per product.
   Jim chose the 1,000 baseline on 2026-12-12 (over 100 and 10,000). It
   is one number in the pricing folder, so he can change it in one line. Dev-plane plans, whose cost follows projects and PRs
   rather than users (CI minutes, the gate, audits), keep the project
   multiples and say so.
2. **Each deployed service declares a traffic profile** in its project's
   `docs/cost.toml`, under a new `[traffic]` table: what one monthly
   active user costs it a month (Worker requests, CPU milliseconds, D1
   rows read and written, KV reads and writes, R2 bytes stored, Auth0
   sign-ins, PostHog events), plus usage that doesn't depend on users at
   all (a poller, crons, the bear_down score feed). `driver` says whose
   users count: `own` (the product's), `suite` (every product's, for the
   shared plane) or `none` (fixed only, for the dev plane).
3. **A default profile stands in for what isn't declared.** A deployed
   product with no `[traffic]`, and any new service a plan adds, uses
   `cost/pricing/default-traffic.toml`. It starts as a reasoned guess and,
   from phase 5, becomes the median of the declared and measured profiles.
4. **Prices live in the repo, one file per vendor**, in `cost/pricing/`:
   each plan's base fee, what it includes and the price per unit past
   that, with `source` and `checked` like `limits.toml`. Cloudflare first.
5. **`cost estimate` does the sums.** The `cost` CLI multiplies each
   profile by the users at each scale, adds fixed usage, sums every
   metric across the account, picks the cheapest plan that covers it
   (free while inside the free limits), prices it, and attributes every
   cent back to the services by their share of the metric, largest
   remainder, so the services add up to the total (the attribution rule
   in [cost.md](../cost.md#accounting-rules)). It prints the `## Cost at
   scale` table, a per-service breakdown and the limit that binds first.
   `--add <profile>` and `--new-products <n>` price what a plan adds.
6. **Estimates stay estimates.** The output goes only in plans, decisions
   and PR descriptions, never in the financial ledger (actual money only)
   and never in a `[[cost]]` entry. Where an estimate goes past a free
   limit, the plan names the paid plan and its price and stops there:
   only Jim moves a vendor to `billed` or raises a budget (decision 0002).

## Options

| Option | Money a month | Claude Code effort | Fits Jim's ask? |
| --- | --- | --- | --- |
| **A. Per-service traffic profiles in `cost.toml`, default profile, priced rollup in the `cost` CLI, scales as users (recommended)** | $0 (reads repo files only) | About 5 sessions over 5 phases, then minutes per new service | Yes |
| B. One suite-wide per-user number, no per-service profiles | $0 | About 1 session | Partly: no per-service rollup, and Blue Eel (static, no backend) would look like Bear Down's live Worker |
| C. Measure only: read Cloudflare analytics and extrapolate | $0 | About 2 sessions | No: no traffic to measure yet, and it can't price a service that doesn't exist |
| D. Keep project-count scales | $0 | None | No |

Option A is B plus per-service detail, and it takes C in as phase 5 once
there is traffic to measure.

## Consequences

- [cost.md](../cost.md#cost-at-scale-plans-and-decisions), the plan
  template in
  [documentation.md](../../../standards/docs/documentation.md#cost-at-scale),
  PR-001's message in `chores pr-body` and the root AGENTS.md line say
  "users" instead of "projects" (phase 4). Records already written keep
  their tables.
- Every product that deploys a Worker or Pages site gets a `[traffic]`
  table; a new rule, COST-011, warns when one is missing (phase 1,
  warning only, like the other phase-1 rules).
- A plan's table can come from one command instead of arithmetic by
  hand, and two plans' estimates use the same prices and users.

## Downsides

- **Profiles are guesses until there is traffic.** A per-user number
  written before launch can be off by 10x. Phase 5 replaces them with
  measured ones from Cloudflare's analytics (read only, never load on
  production, PERF-201), and the table says which profiles are guesses.
- **Prices drift.** Each pricing file carries `checked`; COST-008's
  180-day staleness warning extends to them.
- **Overlap is ignored.** Someone who uses three products counts three
  times toward Auth0's monthly active users. That overstates shared-plane
  cost, which is the safe direction.
- **A 1,000-user baseline is a choice, not a fact.** Jim chose it; it is
  meant to be changed as real users arrive.

## Cost at scale

The design itself: a Rust command reading repo files, so the money is $0
at every scale. The table is in the new form (MAU per product, 5 products
in `preview` or `live` today: bear_down, cahokia, controlled_chaos,
cookbook, sparkhill). The "with every product on the default profile"
column is the kind of answer the command will give, worked by hand from
the default profile in the plan; treat it as illustrative until the
profiles are declared.

| Scale | MAU per product | Money a month (the tool) | With every product on the default profile | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- | --- |
| Now | 1,000 | $0 | $0 | D1 rows read, about 0.7M of 5M a day (13%) | About 5 sessions once, then a few minutes per new service |
| 5x | 5,000 | $0 | $0 | D1 rows read, about 3.3M of 5M a day (67%) | Same |
| 100x | 100,000 | $0 | About $22 on Workers Paid (over Cloudflare's $5 budget), plus Auth0 past its free 25,000 MAU | Auth0 MAU: 150,000 of 25,000, the first wall; Workers requests past 100,000 a day | Same; the command takes under a second |

What gives first as it grows: Auth0's free monthly active users, at
roughly 20,000 MAU per product with 30% signing in. That is the case for
[the backup sign-in vendor](../../../auth_sdk/docs/decisions/0004-backup-sign-in-vendor.md) before any
product gets that big, and it is exactly what the project-count tables
could never show.
