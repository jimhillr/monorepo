# sponsor: threat model and risk assessment

The long form behind [threat.toml](threat.toml), written on 2026-12-12
for the gates before the live Stripe key
([top-tier-gates-before-live-key.md](../issues/top-tier-gates-before-live-key.md)).
"Risk" here means risk to the people who use the portal (the
[glossary](../../standards/docs/glossary.md)): sponsors, and people who
might be tricked in our name. Downsides for us (lost fees, a closed Stripe
account) are listed apart under [Hazards to us](#hazards-to-us).

## What the portal is

```mermaid
flowchart LR
    A[An app's Sponsor link] -->|GET /app?from=tag| W[jimhillr-sponsor Worker]
    W -->|POST /go form| W
    W -->|STRIPE_PORTAL_KEY: create Checkout Session| S[api.stripe.com]
    S -->|session url| W
    W -->|303 to checkout.stripe.com| C[Stripe Checkout]
    C -->|card, name, email| S
    C -->|back to /app/thanks| W
    S -->|receipt email, manage link| P[Sponsor]
    W -.->|app, event, placement| F[Analytics Engine]
```

- **We hold:** funnel counts (app, event, placement) and the Worker's own
  log lines (the app id when a checkout fails). No card, name, email or IP.
- **Stripe holds:** the card, the sponsor's name and email, the payment
  and the subscription. Hosted Checkout keeps us at PCI SAQ A.
- **The one secret:** `STRIPE_PORTAL_KEY`, a restricted key that can only
  create Checkout Sessions.
- **Trust boundaries:** the browser to the Worker (anything in a request
  is untrusted), the Worker to Stripe (the key), and whoever can deploy
  the Worker (the gate, Push Main CI/CD and the Cloudflare account).

## How to read the ratings

Each risk is rated by how likely it is in the next year at our size and
how bad it is for one person when it happens:

| Rating | Means |
| --- | --- |
| Critical | Likely, and it costs people money or exposes their card or identity |
| High | Plausible, and it costs people money or leaves them unable to act on their own payment |
| Medium | Unlikely but harmful, or likely and only annoying |
| Low | Unlikely and minor, or controlled well enough that what is left is minor |

The live key waits until no Critical or High risk is open.

## Risks to sponsors

| ID | Risk | Rating now | Controls today | What closes it |
| --- | --- | --- | --- | --- |
| R1 | **Card data stolen through our page.** | Low | No card field on our origin: Stripe's hosted page takes it. No JavaScript; the CSP allows no script and lets forms post only to us and `checkout.stripe.com`; `frame-ancestors 'none'` stops framing. | Met. Re-check if the page ever adds script. |
| R2 | **Charged a wrong amount or more often than chosen.** | Low | `go::parse` takes only presets or a dollar amount with two decimals between $5 and $1,000, and `once` or `monthly`; an amount typed while a preset is picked is asked about, never guessed; a form with a mistake comes back as it was sent; Stripe's page shows amount and cadence before paying. Tested in `src/go.rs` and `src/pages.rs`, and proven for every amount in `src/verification.rs`. | Met. |
| R3 | **A monthly sponsor can't stop paying, or a refund request reaches nobody.** The page and guide promise both through the Stripe receipt, but nobody has confirmed the Stripe settings that make that true (receipt emails on, customer portal with cancel, manage link in emails, a support email Jim reads). | **High** | Stripe's defaults, unchecked. | [HUM task: set up Stripe self-service](../../issues/human/set-up-stripe-sponsor-self-service.md), then a test-mode run of cancel and refund. |
| R4 | **Stolen cards are tested through our checkout**, so card owners see $5 charges from us and we pay $15 a dispute. | **High** | `GO_LIMITER` (10 a minute per client per location), the $5 minimum, Stripe Checkout's managed CAPTCHA and Radar's default rules. Nothing alerts us to a burst, and the dispute breaker isn't built. | [watch-for-abuse.md](../issues/watch-for-abuse.md) and the money run's breaker ([cost issue](../../cost/issues/sponsor-portal-phase-2-attributed-revenue.md)). |
| R5 | **A look-alike page phishes people** in our name. Our old `workers.dev` address, which anyone can imitate with another account's subdomain, still answers. | Medium | We never take card details; apps link only to the portal; Stripe shows our verified name and the `JIMHILLR APPS` descriptor. | Every page, link and Stripe return names `sponsor.jimhillr.com`; closed when [workers.dev is off](../../infra/issues/workers-dev-off-everywhere.md). |
| R6 | **Sponsors are sent to someone else's checkout** after a deploy token, the Cloudflare account or `main` is taken over. | Medium | Only the gate writes `main`; only Push Main CI/CD deploys; the deploy token is scoped; two-step sign-in on Cloudflare and Stripe. | Since 2027-01-01 the Worker refuses any redirect not on `https://checkout.stripe.com/`, as defense in depth. Someone who replaces the Worker could drop that check, so it stays Medium; a deploy token that reaches only this Worker would lower it ([issue](../issues/deploy-token-reach-before-live-key.md)). |
| R7 | **The live key leaks**, from a variable of the wrong type, an old Worker version or a log. A leaked checkout-only key can make real Stripe pages in our name. | **High** for the live key, Low now | Restricted scope; `SecretKey` can't be printed; `preview_urls = false`; the runbook says type Secret, and every deploy fails on a secret-named binding that isn't a Secret; the Worker refuses any key but a restricted `rk_` one. On 2026-12-08 a test key went on as Text and was rotated. Audited 2026-12-12: [secrets-audit.md](secrets-audit.md). | The deploy token is main-only since 2026-12-13 ([runbook](../../standards/docs/runbooks/move-deploy-token-to-production.md)). Stripe two-step sign-in and a team of one confirmed by Jim, 2026-12-12. |
| R8 | **A sponsor is identified from our logs.** Workers Logs' invocation logs kept every request's headers, the IP address included, for days. | Low (was Medium) | Since 2026-12-12 `wrangler.toml` turns invocation logs off; Analytics Engine gets no identifier. | Met once deployed. The same setting in other Workers is [risk/issues/worker-invocation-logs-keep-ips.md](../../risk/issues/worker-invocation-logs-keep-ips.md). |
| R9 | **People can't tell what is kept about them** (PH-304). | Low (was Medium) | Since 2026-12-27 every page links to `/privacy`: what we keep, what Stripe keeps, for how long, and privacy@jimhillr.com. It is built from [privacy.toml](privacy.toml), so the page and the list can't disagree. | Met once deployed. What a sponsor can see, copy and remove by button is [sponsor-data-rights.md](../issues/sponsor-data-rights.md). |
| R10 | **Script injection** through the `from` tag or a form error. | Low | Every value is escaped; an unknown `from` becomes `other`; the CSP has no `script-src`. Tested in `src/pages.rs` and `src/html.rs`. | Met. |
| R11 | **Spoofed metadata** (a forged `from` or `app`). | Low | Only known apps and placements pass; a forged placement skews our reports, never a person's payment. | Met. |
| R12 | **A dependency is compromised** (`worker`, `serde`, `pay` crates). | Low | Lockfiles, Dependabot, the license audit and code review on every bump. | Met. |

## Hazards to us

Not risks to end users, but they decide whether the portal can keep
taking money:

- **Disputes and card testing** cost $15 each and can close the Stripe
  account; R4's monitoring and the dispute breaker cover them.
- **A wrong business description** (donations instead of sponsorships)
  can close the account; checked by the `stripe-account-settings` row in
  [settings.toml](../../standards/settings.toml).
- **Sales tax:** none is due on perk-free sponsorships per the
  [cost 0001 amendment](../../cost/docs/decisions/0001-sponsorship-portal-and-payments.md);
  a tax professional confirms it before the live key
  ([HUM task](../../issues/human/confirm-sponsorship-sales-tax.md)).
- **The free plan's daily request cap** can take the portal down for a
  day; sponsors lose nothing, we lose sponsorships.

## Review

Re-read this file and `threat.toml` in any PR that adds a route, a
secret, a vendor or JavaScript, and before each phase change in
[live-readiness.md](live-readiness.md).
