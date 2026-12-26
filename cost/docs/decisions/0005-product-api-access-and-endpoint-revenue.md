# cost 0005. Product APIs on `api.<product>.jimhillr.com`, open only to the product's site or by HTTP 402, with revenue booked per endpoint

- Status: Accepted (Jim, 2026-12-13 16:37 UTC, on a decision card: "Accept as written")
- Amended: 2026-12-13, point 2 (named access categories, checked by
  `cost api-check`). Asked by Jim (project thread, 2026-12-13 23:07 UTC:
  "So to clarify our API rules we should probably have two clear
  categories: 1) host restricted and 2) monetized or something so that we
  can clearly define for each endpoint what access is allowed."). The
  classes were `site` and `site-or-402`; the rules behind them are
  unchanged. Jim added a third, `flags` (2026-12-13 23:21 UTC: "Also, we
  can just have flags behind the standard API design and create a third
  option which is flags").
- Amended: 2026-12-14, [every call carries a pass](#amendment-2026-12-14-every-call-carries-a-pass)
  (points 10 to 14), accepted by Jim on a decision card (2026-12-14
  00:08 UTC: "B: one pass model, keep edge rule"). Asked by Jim (project
  thread, 2026-12-14 00:00 UTC: "I wonder if there is an elegant design where we
  use the 402 portion to block/rate limit. Like we provide a 402 approval
  from our own site but it charges $0 which would effectively stop any
  traffic and if someone goes nuts while paying. Also okay").
- Decided by: Jim
- Date: 2026-12-13
- Asked by: Jim (project thread, 2026-12-13 16:17 UTC: "So bear-down-live
  is our first API. No need to change anything yet since I want this to
  land asap, but we should ensure all of our apis for a product land at
  api.{product}.jimhillr.com. Everyone should be protected by a 402x or
  traffic coming from its parent subdomain {product}.jimhillr.com. Not
  sure exactly how to enforce the second part, but design it for me. In
  our accounting we need to document and reconcile every payment via 402
  by endpoint so we can pay the appropriate audiences. For example
  balldontlie doesn't let us resell their data so those payments should
  funnel back up to them.")
- Plan: [Product API access and per-endpoint revenue](../plans/2026-12-product-api-access.md)
- Builds on: [standards 0012](../../../standards/docs/decisions/0012-revenue-and-http-402.md)
  (revenue and HTTP 402), [cost 0001](0001-sponsorship-portal-and-payments.md)
  (sponsorship portal, `pay402`), [standards 0043](../../../standards/docs/decisions/0043-project-subdomains.md)
  (project subdomains), [standards 0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md)
  (products are separate companies), [bear_down 0015](../../../bear_down/docs/decisions/0015-live-data-apart-from-the-simulation.md)
  (BALLDONTLIE live scores)
- Changes: SUB-002 and SUB-004 in [subdomains.md](../../../standards/docs/subdomains.md)
  (adds the nested `api.<site>` Worker host), and the "free allowance" for
  third parties in the [revenue plan](../plans/2026-11-revenue-402.md#3-metering-and-shadow-billing-our-apps-pay-like-anyone-else)
  (third parties now pay from the first call)

Not legal or tax advice.

## Context

Bear Down's live scoreboard (PR
[#1536](https://github.com/jimhillr/monorepo/pull/1536), landing as is)
is our first API, at `bear-down-live.jimhillr.com`. It answers anyone:
its only guard is CORS, which stops other websites' pages but not a
script, so today any program can read our live scores feed for free.

BALLDONTLIE's [terms](https://www.balldontlie.io/terms) (last updated
2026-10-20, read again first-hand on 2026-12-13), section 6:

- We may use its data "for any lawful personal or commercial purpose",
  including selling it inside our own products, with no credit and no
  approval.
- We may **not** "use Data to build or operate a sports-data API or
  equivalent data feed that serves as a substitute" for theirs, and "this
  restriction applies whether you charge for access or provide it for
  free". Our own apps and the backend APIs that support them are allowed.
- The terms have no revenue-share clause. Only "a separate written
  agreement" can change section 6.

So the premise "charge by 402 and send the money back to BALLDONTLIE"
doesn't work: **a scores endpoint that third parties can call, paid or
free, is the substitute feed the terms forbid, and paying them doesn't
cure it.** The honest designs are site-only for their data, or a
written agreement with them, which is Jim's call and not part of this
record.

## Decision

1. **One API host per product: `api.<product>.jimhillr.com`**, served by
   one Worker, `jimhillr-<product>-api`, through a Workers custom domain
   (its own free certificate at any depth, SUB-002). A product's
   endpoints are paths on it (`/v1/live/scoreboard.json`). It may split
   into more Workers behind service bindings only when one outgrows the
   Worker size limit. `api` stays reserved as a first-level label
   (SUB-004). A promoted product takes `api.<its domain>` the same way.
2. **Every endpoint declares exactly one of three access categories**, as
   `access` in the product's `docs/api.toml` ([format and rules](../api.md)):
   - **`site-only`** (host-restricted): answered only for a valid **site
     pass** from the product's own site. Anything else gets `403` with a
     JSON body saying why. Never 402: no one can buy it, and it carries no
     price, `pay_to` or shares.
   - **`monetized`**: a site pass (free to us, shadow-billed), or a
     settled HTTP 402 payment for that call, booked to this endpoint
     (points 5 to 7). Anything else gets the shared 402 body
     ([cost 0001](0001-sponsorship-portal-and-payments.md), point 6).
     Third parties pay from the first call: no free allowance.
   - **`flags`**: the one endpoint, `/v1/flags`, that answers the
     caller's feature flag states and nothing else, for the product's own
     site only (its edge Worker over a service binding, or its pages with
     a site pass or the product's own sign-in token); `preview` states
     only for a verified previewer. Anything else gets `403`, never 402;
     no sources and no money fields
     ([standards 0018](../../../standards/docs/decisions/0018-feature-flags.md)).
   - `cost api-check` fails the audit on an endpoint with no category or
     any other value, a `monetized` endpoint that serves a source whose
     terms forbid it or lacks a price or its own `pay_to`, and a
     `site-only` or `flags` endpoint with money fields (API-001 to API-009).
   - There is no open (free to anyone) category. Adding one is Jim's
     call; a source with `api_resale = false` could never use it.
   - Operational paths (`/livez`, `/readyz`, `/startupz`, `/healthz`,
     `/infoz`, `/version.json`) and the pass mint (`POST /v1/pass`) stay
     open, serve no product data and are not listed.
3. **The site pass is a short-lived signed token that the API Worker
   mints after a Cloudflare Turnstile check** (option C in the plan):
   1. The product's page runs an invisible Turnstile widget for its own
      host and posts the Turnstile token to `POST /v1/pass` on its API
      host.
   2. The API Worker checks `Origin`, calls Turnstile's `siteverify`, and
      requires its `hostname` to be the product's site and its `action`
      to be `api-pass`.
   3. It returns a pass, `v1.<payload>.<tag>`: the payload is
      `{aud, scope: "site", exp, id}` with a 15-minute expiry and a
      random 128-bit `id`, and the tag is HMAC-SHA-256 under a key only
      that Worker holds (two keys at once for rotation). A symmetric
      256-bit MAC is post-quantum safe (security rule 6) and needs no
      shared secret, because the Worker that signs is the one that
      checks.
   4. The page sends it as `Authorization: Bearer` on each call, kept in
      memory: no cookie, and no storage but the tab's own from one page
      load to the next ([cost 0006](0006-site-only-apis-bounded-per-client.md#amendment-2026-12-24-a-reload-keeps-its-pass)). CORS answers only the site's
      origin, with a two-hour preflight cache.
   5. The Worker checks the tag, `aud` and `exp` with no storage, and
      rate-limits each pass `id` (Workers Rate Limiting binding).
   A product with sign-in may also mint a pass from a verified access
   token of its own users instead of Turnstile. **`Origin` and `Referer`
   are only a first filter, never the guard:** any script can set them.
4. **A source's terms decide what may be sold.** Every endpoint lists the
   data sources it serves, and each source records its terms (URL, date
   read, `api_resale = true` or `false`). A check (`cost api-check`, in
   the audit) fails any `monetized` endpoint that serves a source whose
   terms forbid it. **BALLDONTLIE is `api_resale = false`, so every
   endpoint carrying its data is `site-only`, forever, unless Jim signs a
   written agreement with them.** Bear Down's live scoreboard is `site-only`.
   A future paid predictions API may sell our own predictions but must
   never carry a BALLDONTLIE score.
5. **Every 402 payment is attributable to its endpoint without a database
   of ours.** On x402, each `monetized` endpoint has its own receiving
   address (`pay_to`, public in `docs/api.toml`), derived from Jim's
   offline wallet, so the chain itself records which endpoint each
   payment was for. Any card rail added later (API plans) carries
   `endpoint` in the payment's metadata, as the portal already does for
   `app` and `placement`.
6. **Reconcile every payment, then book it per endpoint.** A daily
   workflow matches three records by transaction hash: the API Worker's
   receipt (the `meter` data point with `caller = paid`), the
   facilitator's settle answer, and the transfer to the endpoint's
   address read from a public chain RPC. The chain is the record of
   money. A payment missing from any of the three becomes a FIX issue
   and is not booked until it is explained. At month end `cost money`
   books each endpoint's settled payments as `income:x402` with an
   `endpoint` field, the facilitator's fees as `expense:x402-facilitator`,
   and each upstream share (point 7) as
   `expense:upstream:<payee>` owed through
   `liability:owed-to-upstream:<payee>`, paid by a `[[payment]]`. The
   month's settlements are committed as JSON Lines in
   `<product>/docs/revenue/x402/<yyyy-mm>.jsonl` (hash, endpoint,
   amount, fee, time; no payer address).
7. **Upstream shares are declared per endpoint**: `[[endpoint.share]]`
   with a payee, a percentage of gross, and why (a source's terms, a
   written agreement, or Jim's own choice, such as a voluntary share to
   an open-data project like nflverse, whose data is CC-BY-4.0). The
   payee list, what each is owed and what was paid are on the public
   ledger page. Jim's 1% salary and 1% for the Planet stay on gross
   revenue.
8. **Our own sites don't pay.** Site-pass calls are metered as
   `first_party` and shadow-billed at list price
   ([revenue plan](../plans/2026-11-revenue-402.md)), no money moving.
9. **Bear Down migrates after PR 1536 lands**, not in it: the live
   Worker becomes `jimhillr-bear-down-api` at `api.bear-down.jimhillr.com`
   behind the site pass, the page moves over, and
   `bear-down-live.jimhillr.com` is retired in
   [resources.toml](../../../standards/resources.toml) with Jim's
   approval. Gating that endpoint is the first work after the deploy,
   because the open feed is the use BALLDONTLIE's terms forbid.

## Amendment 2026-12-14: every call carries a pass

Accepted by Jim, 2026-12-14 00:08 UTC (option B). Jim's idea: use the
402 flow itself to block and rate limit, with our own site holding a $0 approval and paying
callers free to go as heavy as they like.

What holds up, checked against points 2 to 8 and PR
[#1585](https://github.com/jimhillr/monorepo/pull/1585):

- **The price is a fine rate limit for paying callers.** Every paid call
  earns more than it costs (Workers Paid is $0.30 a million requests
  against a $0.001 floor), so a heavy payer is revenue, not a hazard.
- **A $0 approval stops nothing by itself.** If anyone can get it, it is
  an open feed. What stops traffic is what it takes to get the $0
  approval: Turnstile on our own page (point 3). So the $0 approval is
  the site pass we already mint, now called what it is.
- **Paying per call doesn't scale.** Past 1,000 settlements a month the
  Coinbase facilitator charges $0.001 each, the whole price floor, so a
  heavy caller paying per call earns us nothing. Paying once for a
  window of calls fixes that.
- **The check still runs in the Worker.** A call refused with 402 or 403
  has already spent a Worker request, and the free 100,000 a day are
  shared by every product in the account. So the edge rule from PR
  [#1585](https://github.com/jimhillr/monorepo/pull/1585) stays, on every
  API host.
- **Site-only data never takes a paid pass.** BALLDONTLIE's terms forbid a
  feed "whether you charge for access or provide it for free", so point 4
  stands, and its endpoints still answer 403 rather than offer a 402 no
  one can pay.

10. **Every call to a product endpoint carries a pass, and every pass is a
    receipt.** One token, `v1.<payload>.<tag>` (point 3), one check in
    `pay_gate`, three ways to mint it:
    - **Site pass, $0:** Turnstile on the product's own page (point 3),
      for 15 minutes at the site's rate.
    - **Sign-in pass, $0:** the product's own users' access token (point
      3), at the site's rate.
    - **Paid pass:** one settled x402 payment (`exact` scheme) buys one
      endpoint for a window at a rate tier, such as one hour at 2 calls a
      second. The payload adds `ep` (the endpoint path) and `tier`, and
      carries no payer address.

    Every mint is metered as a receipt for its endpoint: site and sign-in
    passes at $0 (`first_party`, shadow-billed at list price, point 8),
    paid passes at their price, booked to the endpoint's `pay_to` (points
    5 and 6). The reconcile then matches one settlement per pass instead
    of one per call.
11. **The three categories stay, and each is the set of passes it
    accepts.** `site-only` takes site and sign-in passes; `monetized`
    takes those and paid passes for that endpoint; `flags` takes site and
    sign-in passes and the site's service binding. Names, rules and
    `cost api-check` stay as they are (Jim asked for clear categories on
    2026-12-13), and a `monetized` endpoint also lists its pass tiers.
    Without a pass it accepts, `site-only` and `flags` answer `403` and
    `monetized` answers 402 with its tiers in `accepts`.
12. **The rate limit is the pass's tier.** Each pass `id` is limited by
    the Workers Rate Limiting binding for its tier (one binding per tier,
    10- or 60-second periods). A paid tier's price is its whole capacity
    at the endpoint's per-call price (for example 7,200 calls in an hour
    at $0.001 is $7.20), so a buyer who uses all of it has paid for all
    of it, and wanting more means buying another pass or a bigger tier.
    Our own site's tier is sized for one open page, as today. A pass is
    good only for the endpoint it was bought for, so per-endpoint books
    and `pay_to` stay exact.
13. **x402 clients still work unchanged.** A standard client pays the 402
    and retries the call with `PAYMENT-SIGNATURE`. The Worker settles,
    answers the call and returns the new pass in
    `X-Jimhillr-Pass`, so a client that reads it pays once a window and a
    client that ignores it pays again on its next call, which is its
    choice and our revenue.
14. **What stays at the edge.** Every `api.<product>` host is on its
    zone's per-IP rate limiting rule (PR
    [#1585](https://github.com/jimhillr/monorepo/pull/1585)), generated
    from the products' `docs/api.toml` so a new API can't ship without it.
    It is what keeps a flood of passless calls from spending the
    account's Worker requests. Checking the pass at the edge itself, with
    the WAF's `is_timed_hmac_valid_v0`, was rejected: it needs the Pro
    plan, and the key would sit in the ruleset and so in OpenTofu state,
    which the secrets rules forbid (security rule 4; no secret value in
    OpenTofu state).

### Options for the amendment

| Option | Money a month, Now | Stops passless floods | Paid heavy callers | Change |
| --- | --- | --- | --- | --- |
| A. Keep points 2 and 3 as they are: site pass, per-call 402 | $0 | Edge rule | Pay per call; past 1,000 settlements a month the fee eats the floor | None |
| **B. One pass model, edge rule kept (recommended)** | $0 | Edge rule | One settlement per window, rate set by the tier they buy | `pay_gate` paid pass, tiers in `api.toml`, edge rule from `api.toml` (issue files) |
| C. One pass model, edge rule dropped | $0 | **No**: every refused call spends a Worker request, so a flood takes every product's Workers down on the Free plan | As B | As B, minus the edge rule |
| D. One pass model, pass checked at the edge (WAF HMAC) | Pro plan, about $20 to $25 a zone | Yes, before any Worker runs | As B | Rejected: Pro plan, and the key in OpenTofu state |

### Cost at scale for the amendment

Same users as the decision's [Cost at scale](#cost-at-scale). Paid
figures assume a third of passes are paid at 100x and none before the
revenue plan's phase 5 gates.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (5 products) | $0: no paid endpoint yet; the edge rule is the Free plan's one rule a zone | Workers requests, unchanged at about 3% of 100,000 a day; a passless flood is held at 20 calls in 10 seconds an IP | About 3 sessions (the issue files below) |
| 5x (25 products) | $5 Workers Paid, already required by cost 0004; refused calls that pass the edge rule cost $0.30 a million | The zone's one free rate limiting rule lists every API host in it | About 1 session per new `monetized` endpoint (its tiers) |
| 100x (500 products) | Facilitator $0.001 a settlement past 1,000 a month, per **pass**, not per call: a caller making 100,000 calls a month on one-hour passes settles at most 720 times, about $0.72 in fees against $100 at $0.001 a call | Per-IP limits miss a flood spread over many addresses; on Workers Paid it costs about $0.30 a million refused calls, so a Pro zone (about $20 to $25 a month) for more rules is the next step if one happens | Same per endpoint |

### Downsides of the amendment

- A paid pass is bought capacity, so a buyer who uses less pays for calls
  they didn't make. The `upto` x402 scheme could settle actual use later,
  but it needs a per-pass counter (a Durable Object), so it waits for
  outside demand.
- A rate tier is approximate: the Rate Limiting binding counts per
  Cloudflare location, so a caller spread over many locations can go
  somewhat over its tier.
- `X-Jimhillr-Pass` is our own header, not part of x402, until the x402
  sign-in-with-x extension settles and we can use that instead.

## Options

How the API knows a call came from the product's own site. Money is per
month at Now.

| Option | Money a month | Stops a script? | Privacy | Fits Jim's rules? |
| --- | --- | --- | --- | --- |
| A. `Origin`/`Referer` check alone | $0 | **No**: any script sends the header | Best | No: leaves a free open feed |
| B. Site pass, minted for anyone who asks | $0 | Barely: a script asks first | Good | No, same as A with an extra step |
| **C. Turnstile, then a signed 15-minute site pass (recommended)** | $0: Turnstile is free and unlimited, 20 widgets an account | Yes, short of a person solving it in a real browser, and each pass is rate-limited | Turnstile reads browser signals in Cloudflare, our existing host; no cookie of ours, nothing stored | Yes |
| D. Sign-in only (Auth0 token) | $0 to 25,000 MAU, then Auth0's paid plans | Yes | Every fan needs an account; Bear Down has none | No for anonymous sites; kept as a second way to mint a pass |
| E. Serve the API from the site's own host (same origin) | $0 | No better than A | Best | No: Jim asked for `api.<product>` |
| F. Cloudflare API Shield, mTLS or Bot Management | Enterprise or a paid add-on | Yes | Good | No: paid, and mTLS doesn't fit browsers |

How a payment is tied to its endpoint:

| Option | Money a month | Database | Can we lose the link? |
| --- | --- | --- | --- |
| **A. One receiving address per endpoint (recommended)** | $0; a few cents of gas when Jim moves money out | None | No: it is on the chain |
| B. One address, a receipt log in the product's D1 | $0 within D1 Free | Yes (product_db) | Yes, if the write fails after settle |
| C. One address, Analytics Engine only | $0 | No, but sampled at volume and kept 3 months | Yes: not accounting grade |

## Consequences

- SUB-002 allows `api.<site>.jimhillr.com` for a Worker named
  `jimhillr-<site>-api`, beside `manage.<site>`; SUB-004 keeps `api`
  reserved at the first level.
- New: a `pay_gate` crate in [pay](../../../pay/README.md) (pass mint and
  check, the Turnstile port, the endpoint registry types, and the 402 or
  403 answers, around `pay402`), `docs/api.toml` in each product with an
  API, `cost api-check` in the audit, a Turnstile widget per product site
  and an HMAC pass key per API Worker in `infra` (declared secrets, minted
  and rotated by re-minting), and the reconcile workflow.
- Products' privacy pages say Turnstile runs when the page loads the API.
  A children's app (Blue Eel) gets no Turnstile without Jim's sign-off;
  its endpoints use the sign-in pass or stay off.
- The cryptography inventory gains the pass (HMAC-SHA-256, post-quantum
  safe); x402 signatures are already an exception (cost 0001).
- Bear Down's [paid predictions API issue](../../../bear_down/issues/paid-live-predictions-api.md)
  is bound by point 4.

## Downsides

- Turnstile is a determined scraper's speed bump, not a wall: a person in
  a real browser can still read the page, and anything on a page can be
  copied. The aim is that our API is never an open data feed, which is
  what the terms ask.
- Turnstile is Cloudflare in every product page: one more script, a
  vendor dependency with no second seat yet (the sign-in pass is the
  fallback), and a privacy line to explain.
- Per-endpoint addresses mean many addresses for Jim to manage and gas
  for each payout, and a new endpoint needs Jim to derive an address.
- The Free plan's 20 Turnstile widgets bind before 100x (plan, Cost at
  scale).
- An extra `POST /v1/pass` every 15 minutes per open page.

## Cost at scale

Users per product from [cost 0004](0004-per-user-cost-estimates.md):
1,000 MAU per `preview` or `live` product now (5 today), 5,000 at 5x and
100,000 at 100x, implemented in every one of them. Figures are what this
design adds on top of each API's own calls: about 20 Worker requests per
user a month (passes and preflights), and nothing else billable.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (5 products, 5,000 MAU) | $0: Turnstile, custom domains, certificates and HMAC are free | Turnstile widgets, 5 of 20 (25%); Workers requests about 3,300 a day of 100,000 (3%) | About 8 sessions over the phases, then about 1 a month for reconciliation fixes |
| 5x (25 products, 125,000 MAU) | $0 | Turnstile widgets, 25 of 20: one widget then covers up to 10 product hosts (hostname checked in `siteverify`); Workers requests about 83,000 a day with this alone, so Workers Paid ($5) per [cost 0004](0004-per-user-cost-estimates.md) | About 1 session per new product API |
| 100x (500 products, 50 million MAU) | $5 Workers Paid plus usage, already required by cost 0004; Coinbase's facilitator $0.001 a settlement past 1,000 a month, covered by the $0.001 price floor | Turnstile widgets: Enterprise (quoted) or promoted products move to their own accounts first | Same per product |

## Questions for Jim

One answer covers all: **accept as written** (recommended). Each point
can be overruled on the PR:

1. Turnstile plus a signed site pass ($0), or an `Origin` check only ($0,
   but it leaves an open feed that BALLDONTLIE's terms forbid).
2. Third parties pay from the first call ($0), or keep the revenue plan's
   free daily allowance ($0, but a free open feed again for sources like
   BALLDONTLIE).
3. One receiving address per endpoint ($0 plus a few cents of gas a
   payout), or one address and a receipt table in D1 ($0, but a database
   and a link we can lose).
4. Gate Bear Down's live scoreboard right after PR 1536 deploys
   (recommended, about 2 sessions), or wait for the move to
   `api.bear-down.jimhillr.com`.

For the [amendment](#amendment-2026-12-14-every-call-carries-a-pass):
Jim chose **option B** (one pass model, edge rule kept) on a decision
card, 2026-12-14 00:08 UTC.

Since 2026-12-26 a site pass lasts 12 hours, not 15 minutes
([cost decision 0006](0006-site-only-apis-bounded-per-client.md#amendment-2026-12-26-a-passed-check-lasts-12-hours)).
