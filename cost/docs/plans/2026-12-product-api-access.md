# Plan: product API hosts, site-only or monetized access and revenue per endpoint

Started 2026-12-13 from Jim's request in the project thread (16:17 UTC):

> So bear-down-live is our first API. No need to change anything yet since
> I want this to land asap, but we should ensure all of our apis for a
> product land at api.{product}.jimhillr.com. Everyone should be protected
> by a 402x or traffic coming from its parent subdomain
> {product}.jimhillr.com. Not sure exactly how to enforce the second part,
> but design it for me. In our accounting we need to document and
> reconcile every payment via 402 by endpoint so we can pay the
> appropriate audiences. For example balldontlie doesn't let us resell
> their data so those payments should funnel back up to them.

Decision: [cost 0005](../decisions/0005-product-api-access-and-endpoint-revenue.md)
(accepted 2026-12-13). Not legal or tax advice.

It builds on, and doesn't repeat: the [revenue plan](2026-11-revenue-402.md)
(financial ledger, `meter`, shadow billing, x402 phases and their gates),
the [sponsorship portal plan](2026-12-sponsorship-portal.md#http-402-the-technical-plan)
(`pay402`, the shared 402 body, facilitator seats),
[money.md](../money.md) (accounts and statements) and
[subdomains.md](../../../standards/docs/subdomains.md) (SUB rules).

## Summary

- **Hosts.** Each product's APIs live on one host,
  `api.<product>.jimhillr.com`, served by one Worker,
  `jimhillr-<product>-api`, as a Workers custom domain, which gets its own
  free certificate at the second level (a Pages host there would need
  Advanced Certificate Manager).
- **Access.** Each endpoint is `site-only` (only the product's own pages) or
  `monetized` (the product's pages, or anyone who pays for the call).
  The product's pages prove themselves with a **site pass**: a 15-minute
  token the API Worker signs after a Cloudflare Turnstile check.
- **Vendor terms first.** A source whose terms forbid serving its data as
  an API makes every endpoint that carries it `site-only`, checked in the
  audit. That is BALLDONTLIE today: its terms forbid a substitute data
  feed "whether you charge for access or provide it for free", so sending
  402 money back to them doesn't make it allowed. Bear Down's live
  scoreboard is `site-only` for good.
- **Money per endpoint.** Each paid endpoint has its own x402 receiving
  address, so the chain records which endpoint each payment was for; a
  daily workflow reconciles every payment three ways, and the month's
  books carry revenue, fees and upstream shares per endpoint.

## BALLDONTLIE's terms, read first-hand

From [balldontlie.io/terms](https://www.balldontlie.io/terms), last
updated 2026-10-20, read on 2026-12-13:

| Question | Answer in the terms (section 6 unless noted) |
| --- | --- |
| May we use the data commercially? | Yes: "any lawful personal or commercial purpose", including selling it in our own products, with no credit or approval. |
| May our own site's backend API carry it? | Yes: own apps, websites and the backend APIs that support them. |
| May third parties call an API of ours that carries it? | **No**: no "sports-data API or equivalent data feed that serves as a substitute", and "this restriction applies whether you charge for access or provide it for free". |
| Does paying them a share make it allowed? | No: there is no revenue-share clause. Only "a separate written agreement" changes section 6. |
| Keys | Not shared, sold or moved (section 5); the key stays a Worker secret. |
| Rate limits | The permissions "do not expand your subscription tier, rate limits" (free plan: 5 a minute; one poller, already so). |

So the endpoint that serves BALLDONTLIE scores must be unreachable to
third parties, free or paid. Today `bear-down-live.jimhillr.com` (PR
[#1536](https://github.com/jimhillr/monorepo/pull/1536)) only has a CORS
check, so a script can read it. Gating it is phase 3 below, the first
step after that PR deploys. If Jim ever wants third parties to have
scores, the only route is a written agreement with BALLDONTLIE (or a
licensed feed), priced in its own decision.

Other sources: nflverse's data releases are CC-BY-4.0 (commercial use
with credit), so an endpoint serving our own predictions built on them
can be `monetized` with credit in its docs, once each dataset it uses
is checked (some nflverse datasets come from other sources).

## Hosts

```mermaid
flowchart LR
  subgraph product["Bear Down (one product, one company)"]
    S["bear-down.jimhillr.com<br/>Pages site"]
    A["api.bear-down.jimhillr.com<br/>Worker jimhillr-bear-down-api"]
  end
  F[Fan's browser] -->|page| S
  F -->|"POST /v1/pass (Turnstile token)<br/>GET /v1/live/... (Bearer pass)"| A
  X[Agent or developer] -->|"GET /v1/predictions/... + x402 payment"| A
  X -.->|"GET /v1/live/... → 403, site only"| A
  A --> D[("Scoreboard<br/>Durable Object")]
  D -->|one poller| B[BALLDONTLIE]
```

- SUB-002 gains `api.<site>` beside `manage.<site>`: only a Worker named
  `jimhillr-<site>-api`, after the `<site>` host itself, through
  `nested_worker_host("api.<site>", "<site>-api")` in `zones.rs`.
- One Worker per product keeps each call one Worker request (a gateway in
  front with service bindings would count two against the Free plan's
  100,000 a day). Endpoints are modules in it; a product splits into
  more Workers only past the size limit.
- `bear-down-live.jimhillr.com` moves: the Worker is redeployed as
  `jimhillr-bear-down-api` (its Durable Object only caches the latest
  scoreboard, so a fresh one loses nothing), the page points at the new
  host, and the old host and Worker are retired in `resources.toml`
  (`needs-human`, Jim approves).

## The site pass

```mermaid
sequenceDiagram
  participant P as Page on bear-down.jimhillr.com
  participant T as Turnstile (Cloudflare)
  participant A as api.bear-down.jimhillr.com
  P->>T: invisible widget, action "api-pass"
  T-->>P: Turnstile token (one use, 5 minutes)
  P->>A: POST /v1/pass {token}, Origin: bear-down.jimhillr.com
  A->>A: Origin is the site? rate limit per address (in memory)
  A->>T: siteverify(secret, token)
  T-->>A: success, hostname, action
  A->>A: hostname = site, action = api-pass
  A-->>P: pass v1.<payload>.<HMAC tag>, expires in 15 minutes
  loop every call
    P->>A: GET /v1/live/scoreboard.json, Authorization: Bearer pass
    A->>A: tag, aud, exp; rate limit per pass id
    A-->>P: 200 JSON
  end
  Note over P,A: about a minute before expiry the page asks for a new pass
```

- **Payload:** `{"v":1,"aud":"api.bear-down.jimhillr.com","scope":"site","exp":1765645200,"id":"<128 random bits>"}`,
  base64url, then a base64url HMAC-SHA-256 tag. Verification needs no
  storage and no database. Two keys (current and previous) let the key
  rotate with no failed calls. Bear Down, the first API, keeps them in its
  Durable Object (made from `crypto.getRandomValues`, a new one daily,
  handed only to its own Worker, in memory), so they are no credential to mint or store;
  an API with no Durable Object of its own would use Worker secrets
  declared in `infra` and minted (`API_PASS_KEY_CURRENT`,
  `API_PASS_KEY_PREVIOUS`), never set by hand.
- **Why a MAC, not a signature:** the Worker that mints the pass is the
  one that checks it, so no other party needs a public key. A 256-bit
  symmetric key is post-quantum safe, so no ML-DSA exception is needed.
- **What it carries about the person:** no IP, no user agent, no cookie.
  Since [cost decision 0006](../decisions/0006-site-only-apis-bounded-per-client.md)
  it also carries `cb`, 8 bytes of a keyed hash of the caller's address, so
  it works only from the client that got it. The random `id` lives at most 15 minutes and is used only as a
  rate-limit key, never logged. The only per-address limit is on
  `POST /v1/pass` itself, kept in the Rate Limiting binding's memory.
- **Turnstile:** one widget per product site (Turnstile's Free plan: 20
  widgets, 10 hostnames each, unlimited checks), made in `infra`, its
  secret a declared Worker secret. Mode `invisible` or `managed`, so fans
  see nothing unless Cloudflare is unsure.
- **Sign-in pass:** a product with sign-in may also mint a pass from a
  verified access token (`auth_sdk`'s `token_check`), for its signed-in
  pages and first-party CLIs.
- **Children's apps:** Blue Eel has no API today. If it gets one, it uses
  the sign-in pass or stays off until Jim decides on Turnstile there.
- **Answers:** a `site-only` endpoint without a valid pass answers `403`
  `{"error":"site_only","docs":"https://<product>.jimhillr.com/api"}`; a
  `monetized` endpoint answers the shared 402 body from the
  [portal plan](2026-12-sponsorship-portal.md#one-402-for-every-api),
  without the `free_allowance` field.
- **CORS:** only the site's origin, `Authorization` allowed,
  `Access-Control-Max-Age: 7200`, so a page pays for one preflight every
  two hours.

What it can't do: stop a person who copies what a page shows. The goal is
narrower and enough for the terms: our API is never an open data feed.

## Endpoint registry: `docs/api.toml`

One file per product with an API, read by the Worker's build (a
generated Rust table, so the Worker never parses TOML at runtime) and by
`cost api-check`:

```toml
# bear_down/docs/api.toml
host = "api.bear-down.jimhillr.com"
site = "bear-down.jimhillr.com"

[[source]]
name = "balldontlie"
terms = "https://www.balldontlie.io/terms"
terms_updated = "2026-10-20"
read = "2026-12-13"
api_resale = false   # section 6: no substitute feed, paid or free

[[source]]
name = "nflverse"
terms = "https://github.com/nflverse/nflverse-data"
license = "CC-BY-4.0"
read = "2026-12-13"
api_resale = true
credit = "Data: nflverse (CC-BY-4.0)"

[[endpoint]]
path = "/v1/live/scoreboard.json"
access = "site-only"
sources = ["balldontlie"]

# Later, only past the revenue plan's phase 5 gates:
# [[endpoint]]
# path = "/v1/predictions/{team}.json"
# access = "monetized"
# sources = ["nflverse"]
# price_micro_usd = 1000           # $0.001, the floor
# pay_to = "0x..."                 # this endpoint's own address
# [[endpoint.share]]
# payee = "nflverse"
# percent = 10
# why = "voluntary, Jim's choice"
```

`cost api-check` (in the audit) fails when:

- a `monetized` endpoint lists a source with `api_resale = false`;
- a source has no `terms` or a `read` date older than a year;
- a `monetized` endpoint has no `price_micro_usd` (at least 1,000) or
  no `pay_to`, or two endpoints share a `pay_to`;
- shares add to more than 100%, or a share has no `why`;
- a route in the Worker isn't in the file, or the reverse (from a
  generated route list).

## Money: one payment, from call to books

```mermaid
flowchart TB
  C[Paid call] --> W["API Worker: verify, cheap work, settle, answer"]
  W -->|"meter point: endpoint, caller = paid, tx hash"| AE[(Analytics Engine)]
  W -->|settle| FA[Facilitator]
  FA -->|"USDC to the endpoint's pay_to"| CH[(Base chain)]
  R["Daily reconcile workflow"] --> AE
  R --> CH
  R --> FA
  R -->|"mismatch"| I[FIX issue, not booked]
  R -->|"month end"| J["docs/revenue/x402/yyyy-mm.jsonl"]
  J --> M["cost money: income:x402 per endpoint,<br/>fees, upstream shares owed"]
  M --> L[Public ledger page]
```

1. **At the call.** `pay402` verifies, the Worker does cheap work, settles,
   then answers, as the portal plan says. The `meter` point records
   `endpoint`, `caller = paid` and the transaction hash. The price floor
   ($0.001) covers the facilitator's fee past its free 1,000 a month.
2. **Daily reconcile** (a GitHub Actions workflow running a `cost`
   subcommand, read-only, no secret but a facilitator read key if the
   seat needs one):
   - reads every USDC transfer into each `pay_to` from a public Base RPC;
   - reads the day's `meter` points with `caller = paid`;
   - matches them by transaction hash. Chain transfer with no receipt,
     receipt with no transfer, or a different amount: a FIX issue in the
     product's `issues/`, and the payment is held out of the books until
     it is explained;
   - checks each address's balance equals its opening balance plus
     receipts minus recorded payouts.
3. **Month end.** The workflow opens one PR per product with
   `docs/revenue/x402/<yyyy-mm>.jsonl`, one line per settled payment:
   `{"tx":"0x…","endpoint":"/v1/predictions/{team}.json","micro_usd":1000,"fee_micro_usd":0,"settled":"2027-…Z"}`.
   No payer address: it is public on the chain, but we don't copy it.
4. **Books** (`cost money`, double entry, whole cents, largest remainder
   across endpoints so they sum to the month's total):

   | Money | From | To | Project |
   | --- | --- | --- | --- |
   | Settled payments, per endpoint | `income:x402` (with `endpoint`) | `asset:held-by-jim` (Jim's wallet, until the project has its own) | The product |
   | Facilitator fees | `asset:held-by-jim` | `expense:x402-facilitator` | The product |
   | Upstream share, per endpoint and payee | `liability:owed-to-upstream:<payee>` | `expense:upstream:<payee>` | The product |
   | Payout to a payee | `asset:held-by-jim` or `asset:bank` | `liability:owed-to-upstream:<payee>` (`[[payment]]`) | The product |

   USDC is booked at $1.00 on the settle date; any difference when Jim
   converts is a gain or loss line (a question for the tax
   professional). Jim's 1% salary and 1% for the Planet are on gross
   `income:` as today.
5. **Payouts.** A payee's balance is paid when it passes $10, or yearly,
   by the rail the share names; each payout is a `[[payment]]` with its
   receipt. The public ledger page lists, per endpoint, revenue, fees and
   what each payee is owed and has been paid.

Card "API plans" (portal plan, later) carry `endpoint` in the Stripe
metadata, and a plan covering several endpoints splits by the `meter`
counts of that plan's calls, the same largest-remainder rule.

## Phases

| Phase | What | Needs first | Money | Effort |
| --- | --- | --- | --- | --- |
| 1 | `pay_gate` crate in `pay`: pass mint and check, two-key rotation, Turnstile port with a fake, `site-only` and `monetized` answers, endpoint registry types; fuzz the pass parser | Nothing | $0 | 2 sessions |
| 2 | `docs/api.toml` format and `cost api-check` in the audit; Bear Down's file with BALLDONTLIE as `api_resale = false` | Phase 1 types | $0 | 1 session. Done 2026-12-13 ([api.md](../api.md)), but for matching Worker routes ([issue](../../issues/api-routes-match-registry.md)) |
| 3 | Bear Down: `api.bear-down.jimhillr.com` (SUB-002 helper, Turnstile widget and pass keys in `infra`), Worker renamed `jimhillr-bear-down-api` behind the site pass, page moves, privacy page line, old host retired with Jim's approval | PR 1536 landed and deployed | $0 | 2 to 3 sessions |
| 4 | Reconcile and books: `cost reconcile-402`, the daily workflow, the month files, the new accounts in `cost money`, the ledger page per endpoint; tested on Base Sepolia with the `pay402` pilot | The `pay402` pilot ([issue](../../issues/sponsor-portal-phase-5-pay402-pilot.md)) | $0 | 2 sessions |
| 5 | First `monetized` endpoint on mainnet, with its `pay_to` from Jim's wallet (a human task with a runbook then) | Revenue plan phase 5 gates: outside demand, Coinbase CDP signed off, an offline wallet, a tax view | Fees only out of money received | 1 session |

Each phase is an issue file in its owning project; phase 5 is the
existing gated work, not a new issue.

## Cost at scale

From [cost 0004](../decisions/0004-per-user-cost-estimates.md): 1,000
monthly active users (MAU) per `preview` or `live` product now (5 such
products: Bear Down, Cahokia, Controlled Chaos, Cookbook, Sparkhill),
5,000 at 5x, 100,000 at 100x, every product with an API. What this plan
adds per user a month: about 12 pass mints (each with one `siteverify`
subrequest, not billed) and 8 preflights, about 20 Worker requests. The
APIs' own calls are counted in their own plans.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (5 products, 5,000 MAU) | $0: custom domains, certificates, Turnstile and HMAC are free; the reconcile workflow runs about 1 minute a day | Turnstile widgets, 5 of 20 (25%); Workers requests about 3,300 a day of 100,000 (3%) | About 8 to 9 sessions for phases 1 to 5, then about 1 a month |
| 5x (25 products, 125,000 MAU) | $0 for this plan; Workers Paid ($5) is already needed by cost 0004's estimate | Turnstile widgets, 25 of 20: one widget covers up to 10 product hosts, `siteverify`'s `hostname` keeps them apart; Workers requests about 83,000 a day from passes alone (83%) | About 1 session per new product API |
| 100x (500 products, 50 million MAU) | $5 Workers Paid plus usage (from cost 0004); Coinbase's facilitator $0.001 a settlement past 1,000 a month, covered by the price floor | Turnstile widgets: 50 at 10 hosts each, past Free's 20, so Enterprise (quoted) or promoted products move to their own Cloudflare accounts first ([promotion path](../../../standards/docs/product-lifecycle.md)) | Same per product |

## Downsides

- **Not a wall.** A person in a real browser can read what a page shows,
  and a determined scraper can solve Turnstile now and then; the
  per-pass rate limit keeps that small.
- **One more script on every product page** (Turnstile), with Cloudflare
  as its only seat; the sign-in pass is the fallback, and no product's
  pages break when Turnstile is down: the page shows what it shows today
  without live data.
- **Many addresses.** Each paid endpoint has its own address, and moving
  money out of each costs a little gas. Jim derives one per endpoint
  from his offline wallet (no key in our systems).
- **Rename churn for Bear Down.** The live Worker moves host and name
  once; its fresh Durable Object restarts its poller, no data lost.
- **Service binding counting** is unconfirmed in Cloudflare's docs
  (unreachable from the agents' sandbox on 2026-12-13), which is one
  more reason for one Worker per product rather than a gateway.

## Questions for Jim

In [cost 0005](../decisions/0005-product-api-access-and-endpoint-revenue.md#questions-for-jim):
one answer, **accept as written**, covers them all.

## Sources

- BALLDONTLIE [Terms of Service](https://www.balldontlie.io/terms), last
  updated 2026-10-20, read 2026-12-13.
- nflverse [nflverse-data](https://github.com/nflverse/nflverse-data)
  (CC-BY-4.0), read 2026-12-13.
- Cloudflare Turnstile [plans](https://developers.cloudflare.com/turnstile/plans/)
  (Free: 20 widgets, 10 hostnames each; read through search on
  2026-12-13) and [server-side validation](https://developers.cloudflare.com/turnstile/get-started/server-side-validation/).
- Cloudflare [Workers custom domains, certificates](https://developers.cloudflare.com/workers/configuration/routing/custom-domains/#certificates)
  (cited in [sparkhill decision 0003](../../../sparkhill/docs/decisions/0003-management-app-host.md)).
- Cloudflare [Workers Rate Limiting binding](https://developers.cloudflare.com/workers/runtime-apis/bindings/rate-limit/)
  (GA 2025-09-19; per location, approximate).
