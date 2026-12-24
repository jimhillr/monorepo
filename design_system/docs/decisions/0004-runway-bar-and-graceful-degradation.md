# 0004. A runway bar in every app header, and graceful degradation driven by it

- Status: Proposed
- Date: 2026-12-13
- Deciders: Jim
- Asked by: Jim, 2026-12-13: "We also need to design a reusable interface
  that clearly shows every user the health of our app and it's money
  runway. I envision a tiny bar at the top of the header that shows our
  runway. If it's red the app might go down any minute. If green, good to
  go for awhile, then some way to click it to understand what it is which
  links to our money/sponsor pages to explain why folks should donate.
  Also, we should start including graceful degradation into our design
  system. Based on runway metrics we need to slow down or throttle our
  systems and when someone gets throttled or blocked we inform them of the
  situation and link to sponsorship or money pages."
- Number: project-local, the fourth in design_system.
- Plan: [2026-12-runway-bar-and-degradation.md](../plans/2026-12-runway-bar-and-degradation.md)
- Rules: [degradation.md](../degradation.md) (the DEG rules)
- Related: [repo decision 0012](../../../standards/docs/decisions/0012-revenue-and-http-402.md)
  (the financial ledger and runway), [money.md](../../../cost/docs/money.md)
  (`runway.json`), [cost 0001](../../../cost/docs/decisions/0001-sponsorship-portal-and-payments.md)
  (the sponsorship portal and its one 402), [cost 0002](../../../cost/docs/decisions/0002-vendor-budgets.md)
  (vendor budgets), [free-tiers.md](../../../standards/docs/free-tiers.md),
  [user-trust.md](../../../standards/docs/user-trust.md), the product API
  access design (cost 0005, in progress in a parallel PR), and
  `design_system_dioxus::FundingBanner`, which this replaces.

## Context

Every app is free, runs on free plans or budgets with hard caps, and is
paid for by Jim until sponsors cover it. Two things can stop an app:

1. **Capacity.** A free limit or a vendor budget runs out. Workers stop
   at 100,000 requests a day (error 1027), D1 at 5 million rows read a
   day, and a billed vendor goes red over its budget. This is what "may
   go down any minute" really means: it can happen in hours, on a busy
   game day.
2. **Money.** The ledger's `runway.json` says how many months the money
   lasts. While Jim pays for everything its status is `out` as soon as
   any spend is booked, because the project owes him more than it has
   ([money.md](../../../cost/docs/money.md#runway)). Jim chose to show
   that as-is (below), so the bar is red today and the design keeps that
   red from slowing anyone down.

Today we have pieces but no whole: `FundingBanner` shows a long banner
for `low`, `out` or the daily limit, but nothing ships it real data
(Bear Down passes `Runway::Unknown`); nothing slows anything down before a
cap stops it; and a person who hits a cap sees Cloudflare's error page,
not words from us.

The rules that bound the design: apps never link to GitHub; money pages
are on the app's own origin, prerendered, customer-facing ("free and
stays free"); a sponsorship supports the whole suite and never promises
money goes to one app; nothing internal is exposed; Blue Eel is
analytics-free, so neither the bar nor a throttle may track anyone; and
a sponsorship with a perk becomes a sale with sales tax (cost 0001
amendment), so sponsoring can never buy a faster app.

## Options

1. **A banner only (today's `FundingBanner`), no throttling.** $0 and
   built, but it says nothing while things are fine, can't show "any
   minute", and a cap still ends in a vendor error page.
2. **A per-person meter**: count each visitor's use and slow the heavy
   ones. Fairest on paper, but it needs an identifier (an IP address or a
   cookie) for people who aren't signed in, which is tracking, and Blue
   Eel can't have it.
3. **One health level per product, the same for everyone**, computed
   from the money runway (suite-wide) and the product's own capacity,
   shown as a tiny bar, and driving three degradation modes declared per
   feature. Server-side limits are per route, or per signed-in account
   or per site pass, never per IP. Cost $0 on today's plans.

## Decision

Option 3.

1. **One health level per product: `good`, `watch` or `critical`**
   (green, yellow, red), plus `unknown` when no data shipped. It is the
   worse of two signals:
   - **Money, for the whole suite** (sponsorships fund the suite, so one
     money signal for all): months of runway from `runway.json`, counting
     only money in hand (point 2). `good` at `low_months` (3) or more,
     `watch` from 1 to 3, `critical` under 1 or when the status is `out`.
   - **Capacity, for this product**: each free limit and vendor budget
     the product draws on, as the share used **projected to the end of
     its window** at today's pace. `good` under 70%, `watch` from 70%,
     `critical` from 90% or once any cap is hit.
2. **Only money in hand counts** (Jim, 2026-12-13, on a decision card:
   "No, only money in hand"). Money Jim fronts is owed back to him, so
   it is not funding. While he pays for everything, the money signal is
   `critical` and every app's bar is red, until sponsors cover the
   costs. The explainer says which half made it red: "costs more to run
   than sponsors give, and its maker pays the difference for now" for
   money, "may stop soon" for capacity. The bar tells the truth about
   money; it does not by itself slow anything (point 5).
3. **The runway bar.** `design_system_dioxus::RunwayBar` (and a no-JS
   HTML and CSS version for non-Dioxus apps) is a 4-pixel strip across
   the top of the app header, 6 pixels with a text label in accessible
   mode. It is one link-styled button; pressing it opens a short
   explainer (what the colour means today, that the app is free and
   stays free, that sponsorships support the whole suite) with "Where
   the money goes" (the app's own `/money`) and "Sponsor" (the portal,
   once it takes money). The colour is never the only signal: the
   button's accessible name says the level in words, and each level's
   colour is a theme token that meets 3:1 against the header (WCAG
   1.4.11). It never animates, counts down or guilts.
4. **It tracks no one.** (Where the data comes from changed on
   2026-12-24: [amendment](#amendment-the-data-comes-from-each-products-api-jim-2026-12-24).)
   The bar reads one `health.json` from the app's own origin: the same bytes for every visitor, cacheable, no cookie,
   no identifier, no third-party request, nothing stored. It also turns
   red on its own when the app's API answers with a degraded response
   (point 6) or the host's cap error, so "any minute" shows the minute
   it happens without anything phoning home.
5. **Graceful degradation is declared per feature.** Each app lists its
   features in `docs/degradation.toml` as `essential`, `standard` or
   `optional`, with what each does in each mode. The mode follows the
   product's **capacity** level (or a manual level from Jim), not the
   money level, so a bar that is red only because Jim fronts the costs
   slows nothing:

   | Capacity level | Mode | What happens |
   | --- | --- | --- |
   | `good` | normal | Everything runs. |
   | `watch` | conserve | `optional` features slow or stop (poll less often, no prefetch, lighter images, fewer scheduled runs). Nobody is refused. |
   | `critical` | shed | `optional` off; `standard` routes rate-limited per route, per account or per site pass, with a clear message; `essential` untouched. |
   | cap hit | paused | The vendor refuses our code. Static assets still serve (they don't count toward the Workers cap), so the app shell shows a paused notice from us instead of the vendor's error page. |

   `essential` always includes sign-in, deleting your account or data,
   exporting your data, privacy and safety features, the money page, and
   saving your own work.
6. **One response shape.** A shed request answers `503` with
   `Retry-After`; a rate limit answers `429` with `Retry-After`; `402`
   stays only for "pay for this call" and "out of money", as revenue plan
   rule 3 and cost 0001 say. All of them carry the same JSON body, whose
   type lives in `pay402` (cost 0001) with field names shared with its
   402 (`error`, `reason`, `human`, `docs`), plus optional `level`,
   `message`, `retry_after_s` and `money`. Reasons include `capacity`,
   `runway`, `site_only` (the product API design's 403 for a request
   without a site pass) and the 402 reasons. Every API response also
   carries `x-jimhillr-health: <level>`, which the bar reads.
7. **The same for everyone.** No throttle is ever keyed on whether
   someone sponsors (that would make a sponsorship a sale and pay-to-play),
   on an IP address, or on anything that identifies a person who isn't
   signed in. The one exception is a paid x402 call, which pays its own
   cost and so is never throttled for runway.
8. **Degrade before the cap.** A vendor cap must never be our first
   throttle: `watch` starts at 70% projected so conserve mode has room to
   work. A product `critical` for 7 days running asks Jim a cost
   question (raise a budget, move a vendor to `billed`, or keep shedding),
   because a permanently degraded app hurts the people using it.
9. **Jim can set a level by hand**, with a reason and an end date, in
   `standards/money/health.toml` (in a PR), for a planned outage or a
   test. Agents never do.
10. **Where it lives.** `design_system_health` (a new dependency-free
    crate in `design_system/health/`) holds the levels, thresholds,
    modes and the reader for `health.json`, used by Workers and Dioxus
    alike. `cost health` writes each product's `health.json` from
    `runway.json`, the vendor budgets and the free-limit usage. The rules
    are the DEG rules in [degradation.md](../degradation.md). `Runway`
    and `FundingBanner` move onto it and are retired.

## Jim's answer: only money in hand

Asked on a card (2026-12-13) whether money Jim fronts counts as funding,
with three options at $0 each (count it up to a monthly amount, count
only money in hand, or capacity only), Jim chose **only money in hand**.
So the bar is red in every app today and stays red until sponsors cover
the costs. This also answers the question money.md left for revenue
phase 2: money owed to Jim counts toward `out`.

Two things follow, so that an honest red bar doesn't hurt the people
using the apps (user-trust.md):

- **Degradation modes follow capacity, not money** (point 5). Shedding
  every app today because Jim pays its bills would slow everyone for no
  saving. Jim can still turn on conserve or shed for money reasons with
  a manual level (point 9), and the sponsorship portal plan's "402 while
  the ledger says `out`" should be read the same way: it waits for Jim
  to turn it on, rather than firing on the raw status.
- **The explainer names the cause**, so a red that means "funded by its
  maker" doesn't read as "about to go down".

## Cost at scale

Scales are monthly active users per product (cost 0004), with the 5
products in `preview` or `live` today.

| Scale | MAU per product | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 1,000 | $0. `health.json` is a static asset (free and unlimited on Workers and Pages); `cost health` runs in the existing daily scheduled jobs on the public repo's free runner minutes | None new. Reading usage uses the existing read-only analytics and billing calls | About 6 sessions for the phases, then about half a session per app to adopt |
| 5x | 5,000 | $0 | Bear Down's game-day Workers requests may reach `watch` (70% of 100,000 a day); conserve mode is what keeps it under | Same; a few minutes per new feature to classify it |
| 100x | 100,000 | $0 for the bar and throttles. Without degradation the apps would hit the 100,000 requests a day cap and stop; with it they shed and keep their essentials up, and point 8 brings Jim the real choice (about $5 to $22 a month on Workers Paid, cost 0004) within a week | Workers requests a day, then Auth0's 25,000 MAU (cost 0004) | Same, plus tuning thresholds per product |

Phase 4's live level (an hourly snapshot in each product's KV) adds 24
KV writes a day per product (of 1,000 free) and at most one KV read per
Worker isolate a minute (of 100,000 a day free), at every scale. Whether
the Workers rate-limit binding is billed separately is not stated in
Cloudflare's docs; phase 4 confirms it before use, and falls back to a
per-isolate token bucket at $0 if it is.

## Consequences

- Every app shows the same honest signal in the same place, and every
  person who is slowed or refused hears why from us, with a way to help.
- Hitting a free limit becomes a planned, gentle slowdown instead of an
  outage, which also keeps us on free plans for longer.
- Each feature's importance is written down, which is useful well beyond
  money (an incident can use the same modes).

## Downsides

- **A daily snapshot is a day old.** Capacity can run out faster than a
  daily rebuild; the in-response `x-jimhillr-health` header and the cap
  detection in the browser cover that until phase 4's hourly snapshot.
- **The bar can scare people.** Yellow or red with no context reads like
  a broken app, and with money in hand only, every bar starts red. The
  explainer names the cause and says the app stays free; Jim reviews the words and the look before any app ships it.
- **Thresholds are guesses.** 70% and 90% are starting points; the
  evals in the plan check that no product reached a cap without first
  spending time in `watch`.
- **Per-route limits are blunt.** Without per-person limits, one heavy
  anonymous caller can use a route's whole bucket. The product API
  design's site passes and Turnstile are what stop abuse; these limits
  only protect our budget.

## Amendment: the bar is behind flags (Jim, 2026-12-23)

Jim, 2026-12-23: "For the runway bar, we should have a feature flag in
every app enabling it and a global feature flag enabling it. It can't be
enabled until sponsorship is live and some apps will have it permanently
disabled. Blue eel will likely never have it shown up but we want it there
just in case we want to enable it", and "Things behind feature flags should
be able to be turned on for a subset of users. For example I might want to
turn it on for me so I can test and preview it even though it's not ready
for all users."

1. **Everyone sees the bar only when two flags are both on:** `BAR_ON` in
   `design_system/health/src/switch.rs`, for every app together, and the
   app's own `app_on`. Both are off today. Points 3 and 4 above hold only
   while they are on. An app may keep its flag off for good.
2. **`BAR_ON` can't go on before sponsorship is live:** a test fails unless
   the `sponsor` project's phase is `live`, which only Jim approves.
3. **Chosen people can preview it at any time.** An app with an admin
   declares `runway_bar` in its `authz/flags.toml`
   ([auth_sdk 0007](../../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)),
   with `people_only`, so the Flags page can turn it on for chosen people
   but not for everyone.
4. **The two flags for everyone are compiled in**, so changing one takes an
   approved PR. Most visitors aren't signed in and every page is
   prerendered: a flag read at run time would cost a request on every page
   view and make the bar flash.

The money pages stay public whatever the flags say. Cost: $0 at every
scale in the table above, since a hidden bar requests nothing.

## Amendment: the data comes from each product's API (Jim, 2026-12-24)

Jim, 2026-12-24: "The runway bar data should definitely be supplied by an
API not a json." This replaces the `/health.json` file each site served for
a few hours on 2026-12-24 (points 4 and 10, and the "Cost at scale" row's
"static asset"). No site ships that file any more.

1. **`GET /v1/health` on the product's own API** (`api.<product>.jimhillr.com`,
   [cost 0005](../../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md))
   answers how that product is doing. Blue Eel's has it first; another
   product adds it when it adopts the bar.
2. **It is `site-only`**, like every other endpoint: the product's own
   pages, with a sign-in or a site pass. There is no public category
   (cost 0005 point 2), so nobody else can read it. Everyone it answers
   gets the same answer.
3. **It says only what the bar shows:** the level, the mode, whether money
   or capacity caused it, and when it was made. The months of runway, the
   ledger's status, the meters' names and shares and the reason for a
   manual level stay in the Worker.
4. **When it can't be reached,** refuses, or has no report under 3 days
   old, the strip is neutral ("Health not known") and its explainer says
   only that the app is free and links the money page. Nothing else in the
   app waits for it.
5. **The Worker holds the report** `cost health` makes. Today each deploy
   hands it over in the `HEALTH_REPORT` variable; the
   [daily refresh](../../../operate/issues/runway-bar-daily-health.md) will
   put a fresh one in the product's own storage.

| Option | Money now | Why, or why not |
| --- | --- | --- |
| A file on each site | $0 | Jim ruled it out. Anyone can read it, and only a deploy can change it |
| **A route on each product's API** (chosen) | $0 | Follows the API rules as they are, keeps products independent, and can later answer from live data |
| One shared health service for every product | $0 | One place to refresh, but every product would call another service at run time, which [planes.md](../../../standards/docs/planes.md) keeps to a minimum and nothing here needs |

**What it costs.** While the bar is off, nothing: only people previewing it
ask. With it on, it is one request each time the app loads, two counting
the browser's cross-origin check. Assumed: 10 loads a month for each person,
all of them signed in, on the 5 products of the table above.

| Scale | Requests a month, all products | Money a month |
| --- | --- | --- |
| Now (1,000 a product) | 100,000, 1% of the 10 million Workers Paid includes | $0 |
| 5x (5,000 a product) | 500,000, 5% | $0 |
| 100x (100,000 a product) | 10 million, all of what is included | About $3 at most, at $0.30 a million, once other traffic has used the included requests |

**Downsides.** Someone signed out of Blue Eel would see a gray bar, since
a sign-in is its only pass (cost 0005 allows no Turnstile there without
Jim). A product without an API can't color its bar. The bar now depends on
the Worker, so it can't warn while the Worker is down; the host's cap error
still turns it red (point 4).
