# Plan: a sponsorship portal of our own, HTTP 402 and payments

Started 2026-12-06 from Jim's request in the project thread:

> I am not really happy with our sponsorship going through GitHub. I think
> that will be hard to track and attribute. We likely need our own
> sponsorship portal. This can be in the shared-plane. We have a
> monetization strategy via 402s and sponsorship but we likely need to
> define the technical plan for that. What payment platform should we use.
> Bogan likely needs a shopping cart and all our apps will need attributes
> sponsorship portal. The context we provide in our money disclaimer can
> also likely be centralized in our sponsorship portal to make sure it very
> clean and crisp experience. Design this and backlog it.

and, two minutes later:

> In general I'd like to reduce our dependence on GitHub as much as
> possible and only use it as a forge.

Status: **accepted** (Jim approved PR 1245 on 2026-12-06); phase 0 done, phase 1 in progress. The choices are in
[cost decision 0001](../decisions/0001-sponsorship-portal-and-payments.md);
the work is issue files with `epic: Sponsorship portal / ...` in
[cost/issues/](../../issues/) and, for Bogan's cart,
[bogan/issues/](../../../bogan/issues/).

It builds on, and doesn't repeat:

- the [revenue plan](2026-11-revenue-402.md) and
  [decision 0012](../../../standards/docs/decisions/0012-revenue-and-http-402.md):
  the financial ledger, runway, metering, shadow billing and the x402
  phases. This plan **replaces GitHub Sponsors** in them with the portal and
  gives phases 4 and 5 (HTTP 402) a concrete technical shape;
- [decision 0016](../../../standards/docs/decisions/0016-holding-and-handling-money.md):
  where money is held, GAAP double-entry books, full attribution, and
  "Polar when a card sale is needed", which this plan revisits now that a
  card processor is needed for sponsorships;
- [money.md](../money.md): `received_by = "jim"`, `asset:held-by-jim` and
  money owed back to Jim;
- the [Bogan brief](../../../bogan/docs/plans/2026-11-product-brief.md):
  a curated catalog that links out, with payments left to their own
  decision;
- [`design_system_dioxus::support`](../../../design_system/dioxus/src/support.rs):
  the `SupportNote`, `FundingBanner` and each app's `/money` page;
- the [vendor register](../../../reliability/docs/vendors.md) row 16
  (payments), [planes](../../../standards/docs/planes.md),
  [user trust](../../../standards/docs/user-trust.md),
  [free tiers](../../../standards/docs/free-tiers.md) and
  [security rule 6](../../../standards/docs/security.md#rules)
  (post-quantum where feasible).

Not legal or tax advice. The lines on sales tax and processor terms are
for Jim to confirm, with a professional where it says so.

## Summary

- **One sponsorship portal, ours, at `sponsor.jimhillr.com`** (working
  name, checked before it ships). Every app links to its own page there,
  `sponsor.jimhillr.com/<app>`, with a `from=<placement>` tag. The portal
  hands the person to a hosted checkout with the app and placement written
  on the payment, so every dollar in the ledger says which app and which
  link brought it. No cookies, no trackers, no personal data kept by us.
- **The portal is also where the money story lives.** Each app's page says,
  in customer words, that the app is free, that a sponsorship supports the
  whole suite of apps (Jim, 2026-12-08: no promise the money is spent on
  the app picked; the pick is kept for tracking and accounting), what it
  costs to run and what sponsors gave. It is prerendered
  from the public ledger at build time. Each app's own `/money` page
  shrinks to two lines and a link.
- **GitHub Sponsors goes away** (Jim's new rule: GitHub only as a forge,
  and apps already never link to GitHub). Bear Down's "Sponsor on GitHub"
  link comes off first, before the portal exists.
- **Payment platform: Stripe** as the first seat, **Polar** as the second
  SaaS seat (designed, off), and **BTCPay Server** as the self-hosted seat
  (designed, off), behind one Rust port, toggled from pane. Stripe wins on
  fees (2.9% + 30¢ against Polar's 5% + 50¢ for new accounts), on reach
  (sponsorships, Bogan's marketplace through Connect, and machine payments
  later), and needs no card on file or monthly plan.
- **HTTP 402 gets a technical plan**: a `pay402` crate (x402 v2 now, MPP
  later), one 402 body shape across every API that also links humans to
  the portal (`from=api-402`), the Coinbase facilitator for USDC, and card
  "API plans" sold through the portal only once an API has outside demand.
- **Bogan's cart is Bogan's own**, not the portal's: first a cart that
  splits into one link-out per seller (no money touches us), then, only
  with demand and Jim's yes, Stripe Connect with each seller as the
  merchant of record for their own goods.
- **Cost**: $0 a month fixed, now, at 5x and at 100x. Fees come only out of
  money received. About 10 to 12 Claude Code sessions in all, spread over
  the phases.

## Why our own portal

| Need | GitHub Sponsors | Our portal |
| --- | --- | --- |
| Which app and which link led to a sponsorship | One tier per product is the only signal; no placement, and GitHub's limit is 10 monthly tiers per account | `app` and `placement` written on every payment, read back by the money run |
| Apps never link to GitHub (Jim, 2026-12-05) | Breaks it: the sponsor button *is* a GitHub link | A page on our own domain |
| GitHub only as a forge (Jim, 2026-12-06) | Breaks it | No GitHub dependency |
| One clean money story | Scattered across each app's `/money` page and a GitHub profile | One page per app, same words everywhere |
| Fees | 0% from personal sponsors, up to 6% from organizations | 2.9% + 30¢ (Stripe, US card) |
| Moving a product out (promotion, "separate companies") | Tied to Jim's GitHub account | The product deploys its own copy of the portal library with its own processor account |

GitHub Sponsors' 0% fee is the one thing we give up: on a $10 monthly
sponsorship that is $0.59 a month.

## Shape: a shared-plane library and one shared deployment

Planes rule 1 asks for a library unless a service has a good engineering
reason. The portal is both, on purpose:

- **Libraries** (shared plane, kind library), in a new `pay` project:
  - `pay_core`: the port (`trait Seat`), `Money` in integer cents,
    `Attribution { app: AppId, placement: Placement }`, `Receipt`, and a
    fake seat for tests. No I/O.
  - `pay_stripe`, `pay_polar`, `pay_btcpay`: one adapter per seat, each a
    thin hand-written client over the Worker `fetch` (no vendor SDK, no
    JavaScript), tested against recorded fixtures.
  - `pay402`: the HTTP 402 header and body codec (below).
- **One service** (shared plane, kind service), the `sponsor` project: a
  Rust Worker with prerendered static pages. Its engineering reasons, as
  planes rule 1 asks:
  - **Cost and risk to end users**: one processor account, one set of
    identity checks, tax forms and restricted keys, one reviewed checkout
    path, instead of one per incubating app;
  - **user trust**: one honest money page, reviewed once, the same words
    for every app.
- **Products stay separate companies.** Each app is a tenant of the portal
  (its own page, its own lines in the ledger). A promoted product deploys
  the same libraries as its own portal with its own processor account; the
  steps go in `sponsor/docs/isolation.md` (decision 0026). Bogan's
  commerce never goes through the shared portal at all.
- **Planes rule 4 holds**: the portal never calls pane, the money run or
  any dev-plane service. Apps only *link* to it; the ledger numbers reach
  it at build time.

```mermaid
flowchart LR
  subgraph product[Product plane]
    A1[Bear Down] -->|link ?from=footer| P
    A2[Cookbook] -->|link ?from=banner| P
    A3[API 402 body] -->|link ?from=api-402| P
    B[Bogan cart] -->|its own Connect account, later| S2[(Stripe Connect)]
  end
  subgraph shared[Shared plane]
    P[sponsor Worker<br/>sponsor.jimhillr.com/app] -->|POST /go: create checkout<br/>metadata app, placement| S[(Stripe Checkout)]
    L[pay_core, pay_stripe,<br/>pay_polar, pay_btcpay, pay402]
  end
  subgraph dev[Dev plane]
    M[money run, daily] -->|read-only key: settled charges| S
    M -->|PR: revenue and fee lines| R[(ledger files in the repo)]
    R -->|build time| P
    Pane[pane seat toggles] -->|PR: sponsor/seats.toml| P
  end
```

## The portal

### Pages

| Path | What it shows |
| --- | --- |
| `/` | One short promise ("Our apps are free. A sponsorship supports the whole suite of apps."), the list of apps that take sponsorship, and the overall numbers. |
| `/<app>` | That app's page: the promise, what it costs to run a month, what sponsors gave, how much its maker fronted and has been paid back, the 1% and 1% splits, "gifts aren't tax-deductible", and the amount picker (one-time or monthly; preset amounts and a custom one, $5 minimum). |
| `/<app>/thanks` | After checkout. No upsell, no share buttons. |
| `/go` (POST) | Validates the form, creates a hosted checkout with the seat that is on, and redirects. The only dynamic route. |
| `/version.json`, `/livez`, `/readyz`, `/healthz` | As every deploy must ([deploy/AGENTS.md](../../../deploy/AGENTS.md)). |
| `/llms.txt` | The web standard's agent file (WEB-2xx). |

The Worker renders every page itself (plain string templates in Rust),
because an app page has to carry the link's `from=` tag into its form, and
with no JavaScript only the server can do that; it also gives the funnel
count a place to happen. Only the style sheet, `robots.txt` and
`version.json` are static assets. No JavaScript is needed: the amount
picker is a plain HTML form. (Built 2026-12-07 in `sponsor/`.)

### The money story (centralized disclaimer)

Today each app's `/money` page carries its own copy. The portal takes it
over, so it is written once and reviewed once:

- **Customer words, never internal docs.** No links to the repo, the
  ledger files, decisions or GitHub (AGENTS.md: applications never link to
  GitHub; money pages are customer-facing). The numbers are the same as the
  ledger's, rounded to dollars.
- **Honest in one line each.** "Free, and stays free. Paying unlocks
  nothing; skipping it locks nothing." "Until the app pays for itself, its
  maker fronts its costs and is paid back from sponsorships." "1% of what
  comes in goes to 1% for the Planet and 1% to the maintainer as salary"
  (from [money.md](../../../standards/docs/money.md); user trust outranks a
  cleaner slogan, so the splits are stated, not hidden). "Gifts aren't
  tax-deductible: this is a person, not a charity."
- **Prerendered daily** from the committed ledger (`runway.json` and the
  monthly statement), so it is at most a day behind and needs no runtime
  call.
- Each app's `/money` page becomes two lines (the promise and "See where
  your support goes") linking to `sponsor.jimhillr.com/<app>?from=money-page`.

### Attribution, without tracking

- **The link** is `https://sponsor.jimhillr.com/<app>?from=<placement>`.
  `app` must be a known product (from the portal's `apps.toml`, built
  from each project's `docs/project.toml`); `placement` is a closed enum:
  `footer`, `banner`, `money-page`, `cli`, `api-402`, `email`, `direct`
  (no tag), `other` (an unknown tag). `design_system_dioxus::Support`
  builds the link so apps can't misspell it.
- **On the payment.** `/go` writes `app`, `placement` and the portal's
  version into the checkout's metadata (Stripe `metadata` and
  `client_reference_id = "<app>.<placement>"`). That is the whole
  attribution record, kept by the processor beside the payment.
- **Funnel counts.** The Worker adds one count per page view and per
  checkout started to Analytics Engine: `app`, `placement`, `event`. No IP,
  no user agent, no cookie, no identifier, so a count can't be tied to a
  person (user-trust rule 2). That gives a conversion rate per placement.
- **In the ledger.** The money run books each settled payment as
  `[[revenue]]` with `project = <app>`, `placement = <placement>`,
  `source = "sponsor:stripe:<payment id>"` and `received_by = "jim"`
  (until the project account in decision 0016 exists); the processor fee as
  an expense of the same project; a refund or dispute as negative revenue
  plus its fee. Every entry's postings sum to zero (GAAP books); the
  postings and the reconciliation are in
  ["One path in"](#one-path-in-and-how-it-reconciles).
- **Unattributed money** (someone picks "all apps" on `/`): split equally
  across the apps listed that month, in whole cents, the remainder cents
  going one each to the apps in name order. A stated rule, so the projects
  still sum to the total.
- **Sponsor names stay private.** We never copy names or emails into the
  ledger or the portal; the processor keeps them for receipts.

### One path in, and how it reconciles

Jim, 2026-12-07: "I want as few paths as possible. If stripe goes
directly to our bank account, how does that get reconciled in our ledger.
A big reason for doing our own portal was to ensure traffic goes through
our systems making keeping our ledger much easier."

**One path.** Sponsor money has exactly one way in:

```mermaid
flowchart LR
  A[App link ?from=] --> P[Portal /go]
  P --> C[Stripe Checkout]
  C --> B[(Stripe balance)]
  B -->|automatic payout| K[(Bank: Jim's, then the project's)]
  B -. daily read-only read .-> M[Money run]
  M -->|PR| L[(Ledger files)]
  K -. monthly statement line .-> L
```

- The Stripe account is used **only** by the portal: no Payment Links,
  invoices, manual charges or dashboard sales (the `stripe-account-settings`
  check says so). Every payment therefore starts at `/go` and carries its
  attribution.
- The ledger never books from the bank. It books from Stripe's **balance
  transactions**, which list every movement (payment, fee, refund,
  dispute, payout) with gross, fee and net in cents. The bank only ever
  sees Stripe's payouts, one deposit per payout, never single sponsorships.
- A balance transaction without the portal's attribution is not booked
  silently: the money run lists it in its PR for Jim to name (it should
  never happen; if it does, something outside the one path took money).

**Booking** (double entry, every entry sums to zero; `asset:stripe` is
money Stripe holds for us before it pays out):

| Movement | From | To | Project |
| --- | --- | --- | --- |
| Payment of $10.00, fee $0.59 | `income:sponsorship` $10.00 | `asset:stripe` $9.41, `expense:stripe-fees` $0.59 | The app on the payment |
| Refund or lost dispute | `asset:stripe` | `income:sponsorship` (negative), `expense:stripe-fees` for a dispute fee | The original payment's app (`payment_id`) |
| Payout to the bank | `asset:stripe` | `asset:held-by-jim` (now) or `asset:bank` (once decision 0016's account exists) | `standards`: a transfer, neither income nor expense |

**Reconciliation**, both automatic in the money run:

1. **Stripe side, daily.** The ledger's `asset:stripe` balance must equal
   Stripe's own balance (available plus pending), read with the read-only
   key. A difference fails the run and names the movements since the last
   match.
2. **Bank side, monthly.** Each Stripe deposit on the bank statement must
   equal one payout in the ledger, same amount, within a few days. Jim's
   monthly statement entry already records the closing bank balance
   ([money.md](../money.md)); a Stripe deposit with no matching payout, or
   a payout with no deposit, is flagged. Because every deposit is a whole
   payout, this is one line per payout, not one per sponsor.

So the books follow the money through our systems: portal, then Stripe's
balance, then one transfer to the bank. The bank statement is only a
check, never a source.

### Seats, toggles and hard caps

```toml
# sponsor/seats.toml: the only switch. pane edits it by PR.
[stripe]
state = "on"           # named | designed | ready | on (REL-104)
[polar]
state = "designed"
[btcpay]
state = "designed"
[limits]
min_cents = 500
max_cents = 100000     # one payment; above this, "contact us"
disputes_per_30_days = 2   # at this many, every card seat turns off and Jim is asked
```

- **pane toggles seats** by opening a PR to `seats.toml` (dev plane may
  write into the shared plane; the portal never reads pane). An emergency
  off is the same PR, landed by the gate like any other.
- **No fixed spend can start.** No processor here has a monthly fee or a
  card on file, so fees only come out of money received. The one way to
  lose money is a dispute ($15 at Stripe, more than a small gift), so: a
  $5 minimum, refunds on request with no questions (cheaper than a
  dispute), Stripe's included fraud screening, and the circuit breaker
  above, which the money run enforces by opening the `seats.toml` PR.
- **Cloudflare first, free plan.** Workers Free and static assets; the
  daily request cap is itself a hard cap. No paid plan, no Monetization
  Gateway.

### Security and post-quantum

| Hop | Crypto | Post-quantum? |
| --- | --- | --- |
| Person to portal | Cloudflare edge TLS 1.3 with hybrid X25519MLKEM768 | **Yes**, by default |
| Person to Stripe Checkout | Stripe's TLS | Theirs; inventory exception |
| Portal Worker to Stripe API | Outbound TLS from Cloudflare | Hybrid only if Stripe offers it; inventory exception until then |
| Webhooks (later phases, if any) | HMAC-SHA256 signatures | Yes (symmetric) |
| x402 payments | EIP-3009 signatures on secp256k1 | No, and can't be on today's chains; exception |
| BTCPay | Bitcoin ECDSA and Schnorr | No; exception |

Each exception goes into the cryptography inventory (security rule 6) in
the PR that turns its hop on.

- **Card data never touches us**: hosted checkout only (PCI SAQ A scope).
- **Keys can't move money.** The portal holds one Stripe *restricted* key
  that can only create Checkout Sessions; the money run holds a read-only
  key. Neither can refund or pay out. Jim makes each in Stripe's dashboard
  (no API mints them) and puts it once where its job reads it, the portal's
  as its Worker secret, never in GitHub (Jim, 2026-12-07; stance rule 10;
  [runbook](../../../standards/docs/runbooks/make-stripe-restricted-keys.md)).
  Refunds are Jim's own clicks.
- **Threat model**: `sponsor/docs/threat.toml` covers a forged `from` tag
  (affects only reporting), a flood of `/go` (rate limit, and checkout
  creation is free to us), card testing through our checkout (Stripe's
  screening, the $5 minimum, the dispute breaker), and phishing look-alikes
  (the portal is the only place apps send money, and it says so).

## Payment platforms compared

Fees for a US card, checked by web search on 2026-12-06 (sources at the
end; several vendors' own pricing pages couldn't be fetched from the
sandbox, so the first phase issue re-checks each one on its own page
before anything is built).

| Platform | Fee | Monthly | Merchant of record (carries sales tax) | Donations or sponsorships | Physical goods marketplace (Bogan) | Open source | Fit |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Stripe** (Checkout, Payment Links) | 2.9% + 30¢; +1.5% non-US card; +1% currency conversion; $15 a dispute | $0 | No (Managed Payments adds it for digital goods, about 3.5% more per a competitor's page, unverified; no Connect) | Yes (to confirm for a sole proprietor's sponsorships in its terms) | **Yes, Connect**: $0 to the platform when Stripe handles pricing; $2 an active account + 0.25% + 25¢ a payout if we set pricing | No | **SaaS A, recommended** |
| **Polar** | New accounts since 2026-05-27: 5% + 50¢; +1.5% non-US card; payout fees passed through. Paid plans from $20 a month lower it (secondary source) | $0 on the free plan | **Yes** | Yes, one-off donations with a custom amount | No (digital products and subscriptions) | Yes (Apache-2.0) | **SaaS B, recommended** (designed, off) |
| Paddle | 5% + 50¢ | $0 | Yes | No (software sales) | No | No | Worse than Polar for us |
| Lemon Squeezy | 5% + 50¢; +1.5% non-US | $0 | Yes | Limited | No | No | Owned by Stripe since 2024, reports of invite-only sign-up |
| PayPal | 3.49% + 49¢ checkout; 2.99% + 49¢ cards; 4.99% + 9¢ micropayments; +1.5% non-US (secondary sources) | $0 | No | Yes | Yes (its commerce platform) | No | Dearer than Stripe for every amount over about $3 |
| GitHub Sponsors | 0% personal; up to 6% organizations | $0 | n/a (gifts) | Yes | No | No | **Ruled out**: GitHub only as a forge; apps never link to GitHub |
| Open Source Collective | 10% + processor fees | $0 | Fiscal host | Yes | No | Yes | Takes 10%; no per-link attribution |
| Liberapay | 0% + about 3% processing | $0 | No | Yes, no rewards | No | Yes | No metadata for attribution |
| **BTCPay Server** (self-hosted) | 0%, network fees only | Hosting (FluxCloud about $5 to $10 when on) | No | Yes | No | Yes (MIT) | **Self-hosted seat**: non-custodial, the server holds only a public key; Bitcoin and Lightning only |
| Hyperswitch (self-hosted) | 0% plus each processor's fee | Postgres, Redis and a server | No | Via processors | Via processors | Yes (Apache-2.0, Rust) | Not now: an orchestrator that still needs a processor, and puts card data routing in our PCI scope |
| Coinbase CDP x402 facilitator | First 1,000 settlements a month free, then $0.001 each; verify free | $0 | No | n/a | No | No | **402 facilitator seat A** (from the revenue plan, unchanged) |
| Cloudflare Monetization Gateway | Unpublished; waitlist since 2026-07 | n/a | No | n/a | No | No | Not yet (revenue plan: card on file and a zone needed) |

**Re-checked 2026-12-07 (phase 1).** The sandbox still can't open
stripe.com or polar.sh, so this is from search results quoting them, and
the account opening is the real check. Stripe: 2.9% + 30¢ a US card, 1.5%
more for a non-US card, 1% more for currency conversion, $15 a dispute
(refunded if won), no monthly fee; unchanged. **Stripe's terms**: its help
page "Requirements for accepting tips or donations" allows a *tip* for a
good or service provided and a *donation* only for a specific charitable
purpose, and forbids person-to-person transfers. A sole proprietor's free
app is a service provided, so the portal, the receipts and the account's
business description say **sponsor** (Jim, 2026-12-07: "Can we use
language like sponsor rather than tip?"), described to Stripe as support
for a free app the person uses, and never "donation" or charity. That is wording, not a blocker, so Stripe stays the first
seat; if Stripe refuses the account anyway, Polar (which takes donations)
becomes the first seat ([open-stripe-account.md](../../../standards/docs/runbooks/open-stripe-account.md)).
**IaC**: Stripe publishes an official provider,
[stripe/stripe](https://github.com/stripe/terraform-provider-stripe)
(0.x, generated from its API). Products and prices go in an `infra`
`stripe` stack ([issue](../../../infra/issues/stripe-stack.md)); webhook
endpoints never do, because their signing secret would sit in state
(IAC-002). The account, bank details and API keys stay by hand: no API
makes them.

**Recommendation: Stripe as the first seat.** It is the cheapest card
processor for every amount we expect, has no monthly fee or card on file,
covers all three jobs (sponsorships now, Bogan's marketplace through
Connect later, card API plans and MPP machine payments later), and Claude
knows its API well. It is a new vendor, so it needs Jim's sign-off in the
decision. **Polar** is the second SaaS seat: dearer, but a merchant of
record (useful the day we sell API plans) and open source. **BTCPay
Server** is the self-hosted seat, for the day a SaaS processor drops us or
someone wants to pay without a card. Sponsorships are gifts with no perks,
so they aren't sales and need no merchant of record; sales tax only
matters for API plans (phase 5), where the choice between Stripe Managed
Payments and the Polar seat is made with a tax professional's view.

## HTTP 402, the technical plan

The revenue plan's phases 4 and 5 keep their gates (outside demand, Jim's
vendor sign-off for Coinbase CDP, a wallet whose key never enters our
systems, a tax view, terms and a refund policy). This is how they are
built.

### One 402 for every API

Every API answers a request over its free allowance, or any request while
the ledger says `out`, with the same response:

```http
HTTP/1.1 402 Payment Required
Content-Type: application/json
PAYMENT-REQUIRED: <base64 x402 v2 requirements>      # once phase 5 is on
WWW-Authenticate: Payment ...                         # MPP, if its seat is on

{
  "error": "payment_required",
  "reason": "free_allowance_used",       // or "project_out_of_money"
  "price": { "amount_micro_usd": 1000, "per": "request" },
  "free_allowance": { "per_day": 1000, "resets_at": "2026-12-07T00:00:00Z" },
  "human": "https://sponsor.jimhillr.com/bear-down?from=api-402",
  "docs": "https://bear-down.jimhillr.com/api"
}
```

- `human` sends a person (not an agent) to the portal, so API income from
  people is attributed like any other.
- An agent with a wallet pays by retrying with `PAYMENT-SIGNATURE`
  (x402 `exact`), or later with an MPP credential.

### The `pay402` crate

- Rust, `serde`, compiles to `wasm32-unknown-unknown` for Workers; no
  tokio, no chain client (the `x402-rs` crate pulls both in, so we don't
  depend on it).
- Builds `PAYMENT-REQUIRED`, parses `PAYMENT-SIGNATURE`, calls the
  facilitator's `verify` and `settle` through a `Facilitator` port, and
  writes `PAYMENT-RESPONSE`. Header types are tested against the published
  x402 v2 examples.
- **Order**: verify, cheap work, settle, then return the result; expensive
  work only after settle; reconcile `settlement_pending` by transaction
  hash, never retry blindly; idempotency by payment nonce.
- **Price floor** $0.001, so the facilitator's fee past its free tier can
  never exceed what we're paid.
- **Free-tier guard**: at 900 settlements in a month the API stops offering
  x402 and answers with the `human` link only, until the 1st.
- `meter` (revenue phase 3) records each call with `caller = paid` and the
  settlement id; the money run books x402 revenue per project with
  `placement = "api-402"`.

### Facilitator seats

| Seat | Who | State |
| --- | --- | --- |
| SaaS A | Coinbase CDP facilitator (USDC on Base) | `designed`; needs Jim's vendor sign-off at phase 5 |
| SaaS B | Stripe machine payments (MPP: cards and stablecoins) | `named`; uses the Stripe account from this decision |
| Self-hosted | Our own facilitator (`x402-rs` on FluxCloud) | `named`, off: it needs a hot wallet with gas, which our rules forbid until a signing setup keeps the key offline |
| Testnet | x402.org facilitator, Base Sepolia | Phase 4 pilot, no account, no money |

### Card buyers of APIs: "API plans", later

A person who wants more than the free allowance and has no wallet buys a
monthly API plan on the portal (`/<app>/api`). The plan is a
subscription to a higher daily allowance for a month, never prepaid
credit or a balance (no stored value). The portal issues an API key whose
hash goes into the app's own tenant-scoped D1 table (decision 0021), and
the API checks it. This is a sale of a digital service, so it waits for a
tax professional's view and goes through a merchant of record (Stripe
Managed Payments or the Polar seat, whichever is cheaper on that day's
pages).

## Bogan's shopping cart

Bogan is a product (a separate company), so its commerce is its own and
never passes through the shared portal. It reuses the `pay` libraries.

1. **Now: a cart that links out ($0, no vendor).** Buyers add listings from
   several sellers; the cart groups them by seller and shows one "Buy from
   <seller>" button per group, each going to that seller's own store
   (`buy_url`). The cart lives in the page's URL (shareable, nothing
   stored); saving it in the browser is an opt-in with a plain note. No
   money touches Bogan, no sales tax, no refunds, no payouts. A "Support
   Bogan" link goes to the portal with `from=cart`.
2. **Later, only with demand and Jim's yes: Stripe Connect.** Bogan runs its
   own Connect platform account. Each seller connects a Standard account
   with its own Stripe dashboard; payments are **direct charges**, one
   checkout per seller group, so **the seller is the merchant of record**
   for their own goods: their sales tax, shipping, refunds and disputes.
   Bogan never holds buyers' money, and with "Stripe handles pricing"
   Connect costs Bogan $0. Any Bogan commission (an application fee) is
   Jim's call in Bogan's own decision record. A cart with several sellers
   still needs one checkout per seller; that is the honest shape for a
   marketplace whose point is knowing who you buy from.

This answers the open
the old Bogan payments-decision issue, which this PR closes; the
Connect phase writes Bogan's own decision record for the details (fees,
commission, seller terms).

## GitHub Sponsors, wound down

1. **Now (phase 0)**: Bear Down's footer stops linking
   `github.com/sponsors/jimhillr`; `Support` goes back to "We don't take
   money yet" until the portal is live. `SPONSOR_LABEL` "Sponsor on
   GitHub" is removed.
2. **When the portal is live**: every app links to it; the GitHub Sponsors
   listing is closed by Jim (a human task with a runbook, since only he can
   close it), after telling any existing sponsor where to move. Payouts
   already received stay in the ledger as `source = "sponsors:github"`.
3. The `github-sponsors-payouts` setting in `standards/settings.toml` and the
   [set-up runbook](../../../standards/docs/runbooks/set-up-github-sponsors.md)
   are retired in that PR.

## Phases

Each phase is one or more issue files (`epic: Sponsorship portal /
Phase N: ...`). Nothing past phase 0 starts until Jim accepts the decision.

| Phase | What | Vendor | Money | Claude Code |
| --- | --- | --- | --- | --- |
| 0 | Take the GitHub Sponsors link out of Bear Down and `Support` | None | $0 | Under 1 session |
| 1 | Human tasks and runbooks for the Stripe account and its two restricted keys; re-check every fee on the vendors' own pages; the `pay` project with `pay_core` and `pay_stripe` | Stripe (sign-off in this decision) | $0 | About 2 sessions |
| 2 | The `sponsor` project: Worker, pages, `/go`, `seats.toml`, name check, isolation guide, user docs, cost and threat files, crypto inventory lines; the money run books attributed revenue | Stripe, Cloudflare | $0 + fees on gifts | About 3 sessions |
| 3 | Every app and CLI links to the portal with a placement; apps' `/money` pages shrink; pane seat toggles and the placement report; GitHub Sponsors closed | None | $0 | About 2 sessions |
| 4 | Polar and BTCPay adapters behind the port, both off (REL-104 `ready`) | Polar sign-off when turned on; FluxCloud already approved | $0 while off | About 2 sessions |
| 5 | `pay402` and the testnet pilot (revenue phase 4); mainnet and API plans only past the revenue plan's gates | CDP at mainnet | $0 | About 2 sessions, then 2 more if mainnet goes ahead |
| Bogan | Link-out cart now; Connect later behind its own decision | Stripe (Bogan's own account) later | $0 | About 1, then about 4 |

## Cost at scale

Projects counted as in the revenue plan: 27 now (10 web apps).

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| **Now** (27 projects, 10 apps) | $0 fixed. Fees only from gifts received: 2.9% + 30¢ each ($0.59 on $10). | Workers Free 100,000 requests a day, account-wide: the portal adds a few hundred at most | About 10 to 12 sessions over all phases, plus about 1 for Bogan's cart |
| **5x** (135 projects, 50 apps) | $0 fixed; same fee share | Same Workers limit; the portal stays under 1% of it. Analytics Engine counts far under its free writes | A few lines per new app (a placement link), inside its own work |
| **100x** (2,700 projects, 1,000 apps) | $0 fixed; at this volume Stripe offers negotiated rates. If the self-hosted seat is on, FluxCloud about $5 to $10. If Bogan's Connect is on, $0 to Bogan (sellers pay their own fees) | Workers Free's account-wide daily cap is shared by every app; promoted products move to their own portal and account first | Same per app; the attribution report is automatic |

The financial ledger records only the fees actually paid, never these
estimates (AGENTS.md: actual money only).

## Downsides

- **We pay fees GitHub Sponsors didn't charge** (about 6% on a $10 gift).
  Accepted for attribution, our own domain and Jim's GitHub rule.
- **Stripe's terms for sponsorships to a sole proprietor** must be
  confirmed when the account opens; if Stripe won't take them, Polar (which
  supports donations) is the first seat instead, at a higher fee.
- **A dispute can cost more than a small gift.** The $5 minimum, refunds on
  request and the dispute breaker bound it.
- **One shared portal is a shared dependency** for incubating apps. It is
  only a link target (an app keeps working if it is down) and each product
  can leave with its own copy.
- **Stripe is a single seat until phase 4.** If Stripe drops the account,
  sponsorship pauses until Polar is turned on; the apps themselves are
  unaffected.
- **Funnel counts are a small form of measurement.** They hold no
  identifiers and are disclosed on the portal page.

## Not doing

- No GitHub Sponsors, GitHub Pages or any GitHub feature beyond the forge.
- No ads, affiliate links, perks for paying, paywalls or countdowns.
- No cookies, third-party scripts or personal data kept by us; no Stripe
  JavaScript on our pages (hosted checkout only).
- No prepaid credits, balances or tokens (stored value).
- No keys in any system that can move money out.
- No Cloudflare Monetization Gateway while it needs a card on file.

## Sources

Searched 2026-12-06 (pages as summarized by search; vendors' own pages
where named):

- Polar: [pricing](https://polar.sh/resources/pricing),
  [Introducing Polar Plans (May 2026)](https://polar.sh/blog/introducing-polar-plans),
  [donations](https://docs.polar.sh/donations),
  [plans (secondary)](https://apis.io/plans/polar-sh/polar-sh-plans-pricing/).
- Stripe: [Connect pricing](https://stripe.com/connect/pricing),
  [Monetizing payments with Connect](https://support.stripe.com/questions/monetizing-payments-with-stripe-connect),
  [Managed Payments eligibility](https://docs.stripe.com/payments/managed-payments/eligibility),
  [card fees (NerdWallet)](https://www.nerdwallet.com/business/software/learn/stripe-fees),
  [Managed Payments fees (Dodo Payments, a competitor)](https://dodopayments.com/blogs/stripe-managed-payments-fees-explained).
- Paddle and Lemon Squeezy: [comparison (dev.to)](https://dev.to/jettfu/stripe-vs-paddle-vs-lemon-squeezy-fee-comparison-2026-2c77),
  [Paddle vs Lemon Squeezy (Rework)](https://resources.rework.com/tools/billing-revenue/paddle-vs-lemon-squeezy).
- PayPal: [fees 2026 (Checkout Page)](https://checkoutpage.com/blog/paypal-fees).
- Coinbase CDP: [facilitator](https://docs.cdp.coinbase.com/x402/core-concepts/facilitator).
- Cloudflare: [Announcing the Monetization Gateway](https://blog.cloudflare.com/monetization-gateway/).
- BTCPay Server: [DigitalOcean marketplace page](https://docs.digitalocean.com/products/marketplace/catalog/btcpay-server/index.html.md).
- Hyperswitch: [on Linux (TecMint)](https://tecmint.com/hyperswitch-on-linux).
- GitHub Sponsors, Open Source Collective and Liberapay: as checked
  2026-11-27 in the [revenue plan](2026-11-revenue-402.md#donation-platforms).
