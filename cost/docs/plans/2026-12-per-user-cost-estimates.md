# Plan: per-user cost estimates

Started 2026-12-12 from Jim's request in the project thread:

> So we currently give cost estimates based on number of services, but
> that isn't very useful since we don't have users. I think we should
> design a better way to estimate our future cost based on users and
> average estimated user traffic. Each service should somehow estimate a
> users traffic and then we can estimate cost for each service and roll
> that up. For new services or future service additions we can use some
> average.

The decision is [cost 0004](../decisions/0004-per-user-cost-estimates.md).

## Goal

One command answers "what would we pay at N users?" for the whole suite,
service by service, from numbers each service declares about one user,
with the same prices and the same users in every plan.

## Design

```mermaid
flowchart LR
    P["&lt;project&gt;/docs/cost.toml<br/>[traffic] per user + fixed"] --> E
    D["cost/pricing/default-traffic.toml<br/>for undeclared and new services"] --> E
    S["cost/pricing/scales.toml<br/>MAU per product at Now, 5x, 100x"] --> E
    V["cost/pricing/&lt;vendor&gt;.toml<br/>plans, included, unit prices"] --> E
    L["standards/radar/limits.toml<br/>free limits"] --> E
    E["cost estimate"] --> T["## Cost at scale table<br/>per-service breakdown<br/>limit that binds first"]
```

### A traffic profile per service

Each project that deploys something adds a `[traffic]` table to its
`docs/cost.toml`. Metric names are the `limits.toml` keys without their
period (`workers_requests_per_day` is `workers_requests`); per-user
numbers are **a month per monthly active user**, and bytes are what one
user keeps stored.

```toml
# bear_down/docs/cost.toml
[traffic]
driver = "own"            # own: this product's MAU. suite: every product's
                          # MAU (shared plane). none: fixed only (dev plane).
signed_in_percent = 0     # share of users who sign in, whole percent (Auth0 MAU)
guess = true              # true until phase 5 measures it
notes = "A fan opens the app about 6 times a game week, 4 game weeks a month."

[traffic.per_user]        # a month, per monthly active user
workers_requests = 120    # live scoreboard polls while a game is on
workers_cpu_ms = 240
d1_rows_read = 0
kv_reads = 0

[traffic.fixed]           # a month, whatever the number of users
workers_requests = 16000  # Durable Object alarms, about 4,000 a game day
balldontlie_requests = 50000
```

Static pages served by Cloudflare Pages are free and unmetered, so a
static product (Blue Eel today) declares only what its Functions or
Workers do. A project with `driver = "none"` (pane, the gate) has only
`[traffic.fixed]`.

### The default profile

`cost/pricing/default-traffic.toml` is a profile like any other, used for
a deployed product with no `[traffic]` and for a service a plan adds. It
starts as this guess (a typical app with a small API behind it):

| Metric, per MAU a month | Default | Reasoning |
| --- | --- | --- |
| Worker requests | 40 | 8 visits, 5 API calls each; pages are static |
| Worker CPU ms | 200 | 5 ms a request |
| D1 rows read | 4,000 | 100 rows a request |
| D1 rows written | 20 | a few saves a visit |
| KV reads | 40 | one flag or config read a request |
| R2 bytes stored | 1 MB | a user's saved data and backups |
| Analytics Engine points | 40 | one a request (telemetry) |
| Signed-in share (`signed_in_percent`) | 30% | apps that offer accounts |
| PostHog events | 0 | apps are analytics-free unless their `cost.toml` says otherwise |

From phase 5 the file is regenerated as the median of every measured
profile, with the date and the sample size in its header.

### Users at each scale

`cost/pricing/scales.toml` holds the MAU per product at each scale
(1,000, 5,000 and 100,000 per product, decision point 1) and which
phases count as products (`preview` and `live`). Shared-plane services
with `driver = "suite"` see the sum over products. Promoted products move
to their own accounts (products are separate companies), so the command
prices a promoted product's account on its own.

### Prices

One file per vendor in `cost/pricing/`, next to `cost/budgets/`:

```toml
# cost/pricing/cloudflare.toml
vendor = "Cloudflare"
source = "https://developers.cloudflare.com/workers/platform/pricing/"
checked = "2026-12-12"

[[plan]]
name = "Workers Paid"
blip = "Cloudflare Workers"
cents_a_month = 500

[[plan.metered]]
metric = "workers_requests"
included = 10_000_000     # a month
price_micro_usd = 300000   # $0.30, in millionths of a dollar
per = 1000000

[[plan.metered]]
metric = "workers_cpu_ms"
included = 30_000_000
price_micro_usd = 20000
per = 1000000
```

As built (2026-12-23, with pane decision 0004): prices are whole
millionths of a dollar per `per` units, so the sums stay in integers, and
each file lists the plan we are on with its allowances a month (the
account is on Workers Paid, so its $5 counts at every scale). A metered
line with no price is a hard limit (Auth0 Free's 25,000 monthly users):
past it the estimate says "past free, no price" rather than guess.
Every number but Analytics Engine's was re-checked against the vendor's page
before it was committed (that one is a phase 1 to-do).

### The command

```bash
cargo run --quiet --manifest-path cost/Cargo.toml -p cost_cli -- estimate
cargo run --quiet --manifest-path cost/Cargo.toml -p cost_cli -- estimate --add default --new-products 2
cargo run --quiet --manifest-path cost/Cargo.toml -p cost_cli -- estimate --add path/to/plan-profile.toml --json
```

For each scale it:

1. takes each service's profile (declared, else the default), multiplies
   `per_user` by its users and adds `fixed`;
2. sums every metric across the account (or per promoted product's
   account);
3. compares each sum with its free limit; inside all of them is $0, past
   one picks the cheapest plan in `cost/pricing/` that covers it, and a
   vendor with no priced plan past its limit is printed as "past free,
   no price" (Auth0 today) rather than guessed;
4. prices it in whole cents, and attributes the plan fee and each
   metered charge to services by their share of the metric, largest
   remainder, so services sum to the total;
5. prints the `## Cost at scale` table (Scale, MAU per product, money a
   month, tightest limit with its percentage, a blank Claude Code column
   for the author), the per-service breakdown, which profiles are
   guesses, and whether the total is over the vendor's budget in
   `cost/budgets/`.

It reads only repo files and needs no network, like `cost check`. The
logic is pure functions in `cost_model`, so pane can show the same
numbers later.

### How plans use it

A plan runs `cost estimate`, adding its new service's profile with
`--add` (or `default` while it can't say), and pastes the table. The PR's
Cost changes still names Now, 5x and 100x (PR-001), now in users:
`Now (1k MAU/product): $0. 5x: $0 (D1 reads 67%). 100x: ~$22/mo + Auth0
past free.` Dev-plane plans (CI, gate, audits) keep project multiples and
say so.

## Phases

Each phase is an issue file in [cost/issues/](../../issues/) with
`epic: Per-user cost estimates / Phase N`. Nothing past phase 0 starts
until Jim accepts the decision.

| Phase | What | Money | Claude Code |
| --- | --- | --- | --- |
| 0 | This decision and plan | $0 | This session |
| 1 | `[traffic]` in the `cost.toml` model, `cost/pricing/` files (Cloudflare first, then Auth0, PostHog), `scales.toml`, the default profile, COST-011 (deployed product with no `[traffic]`, warning), staleness for pricing files | $0 | About 1 session |
| 2 | `cost estimate`: rollup, plan choice, pricing, attribution, Markdown and JSON output, `--add` and `--new-products` | $0 | About 1 to 2 sessions |
| 3 | `[traffic]` for every `preview` and `live` product and the shared-plane Workers (bear_down, cookbook, sparkhill, cahokia, controlled_chaos, sponsor, telemetry) | $0 | About 1 session |
| 4 | Switch the rule text: "Cost at scale" in cost.md, the template in documentation.md, PR-001's message in `chores pr-body`, the root AGENTS.md line, the glossary | $0 | Under 1 session |
| 5 | Measured profiles: a monthly read-only job reads Cloudflare analytics (requests, CPU, D1, KV per Worker) and the MAU each product counts without tracking, writes measured per-user numbers next to the declared ones, flags a 3x gap, and regenerates the default as their median | $0 (Analytics GraphQL is free; read-only token) | About 1 to 2 sessions |

## Cost at scale

Same as [the decision](../decisions/0004-per-user-cost-estimates.md#cost-at-scale):
the tool is a Rust command over repo files, $0 at every scale and about
5 sessions once. Worked example of its output, by hand with every one of
the 5 products on the default profile:

| Scale | MAU per product | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 1,000 | $0: everything inside Cloudflare's and Auth0's free limits | D1 rows read, about 0.7M of 5M a day (13%) | About 5 sessions once |
| 5x | 5,000 | $0 | D1 rows read, about 3.3M of 5M a day (67%) | A few minutes per new service |
| 100x | 100,000 | About $22 on Cloudflare (Workers Paid $5, requests $3, CPU $1.40, KV reads $5, R2 $7.35), over its $5 budget; Auth0 past free, unpriced | Auth0 MAU, 150,000 of 25,000 free | Same |

The 100x row would stop at Workers Paid and ask Jim to raise the
Cloudflare budget, and it shows that Auth0 binds long before Cloudflare
does.

## Downsides

- Profiles are guesses until phase 5; the table marks them.
- Prices drift; pricing files carry `checked` and go stale at 180 days.
- Users of several products are counted once per product, which
  overstates shared-plane cost.
- A per-month profile hides peaks: Bear Down's game-day spike can pass
  Workers' 100,000 a day while the monthly average looks fine. Phase 2
  takes an optional `peak_day_share` per profile and checks daily limits
  against the peak day, not the average.

## Questions for Jim

1. ~~Is 1,000 monthly active users per product the right baseline for
   "Now"?~~ Answered: Jim chose 1,000 per product (2026-12-12), over 100
   and 10,000. It is one line in `scales.toml`.
2. Should dev-plane plans keep project multiples, as proposed, or also
   move to users (agents and Jim as the users)?
