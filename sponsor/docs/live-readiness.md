# sponsor: readiness for the live Stripe key

Jim, 2026-12-09: "Before we turn on the real thing, we should ensure our
sponsor page goes through all the promotion gates required to be a top
tier application." This page checks the portal against every
[phase gate](../../standards/docs/product-lifecycle.md#phase-gates) up to
`live` and every
[promotion gate](../../standards/docs/product-lifecycle.md#promotion-gates)
that applies to a shared-plane service, as of 2026-12-12. Each gate that
isn't met has an issue file. The live key
([stripe-key-on-worker.md](../issues/stripe-key-on-worker.md)) waits until
every row below is Met or N/A and Jim signs off.

The portal is in phase `building` ([project.toml](project.toml)): it is
deployed, but only test-mode payments are possible. The risks behind these
gates are in [threat.md](threat.md).

## Phase gates

| Gate | Status | Evidence or issue |
| --- | --- | --- |
| PH-101 folder, user guide, `project.toml` with `phase` | Met | [README](../README.md), [user guide](user/README.md), [project.toml](project.toml) |
| PH-102 mission and roadmap | N/A | Only for `product` projects; sponsor is `shared` |
| PH-103 name check | Met | [names/sponsor-jimhillr-com.md](names/sponsor-jimhillr-com.md), verdict clear |
| PH-201 accepted plan with cost at scale | Met | [Sponsorship portal plan](../../cost/docs/plans/2026-12-sponsorship-portal.md), cost decision 0001 |
| PH-202 work as issue files | Met | [issues/](../issues/) |
| PH-203 `mise run ci` green on `main` | Met | Push Main CI/CD deploys it from `main` |
| PH-204 cost and threat files pass | Met | `threat check`: 0 findings (2026-12-12); [cost.toml](cost.toml) |
| PH-301 deployed at `sponsor.jimhillr.com` with `/version.json` and health paths | Met | Health paths and `/version.json` answer on `sponsor.jimhillr.com` (checked 2026-12-24) |
| PH-302 a `must` per journey with a green production eval | Not met | [requirements-and-evals.md](../issues/requirements-and-evals.md) |
| PH-303 user guide passes DOC-005 to DOC-008 | Met | `chores user-docs`: no findings for sponsor |
| PH-304 user trust: data named, privacy page, live check, no Critical or High | Not met | Data named in [threat.toml](threat.toml); privacy page at `/privacy` since 2026-12-27, from [privacy.toml](privacy.toml) (SPON-002); High risks R3, R4 and R7 in [threat.md](threat.md) |
| PH-305 name has no open conflict | Met | Same record as PH-103 |
| PH-306 Getting help says how to reach us | Not met | The guide points at the support email on the Stripe receipt, which nobody has confirmed: [HUM task](../../issues/human/set-up-stripe-sponsor-self-service.md) |
| PH-307 free plans, `cost check` passes | Met | Workers Free, Stripe has no monthly fee ([cost.toml](cost.toml)) |
| PH-401 musts green in production for 14 days | Not met | Needs PH-302 first |
| PH-402 watched by operate with paging | Not met | [watch-for-abuse.md](../issues/watch-for-abuse.md), after operate's watchdog |
| PH-403 backups inventory and export | Met | No store holds anything about a person; the funnel counts are Analytics Engine, tier 4 "accept the loss" in the [backups inventory](../../reliability/docs/backups/inventory.md) |
| PH-404 no open FIX, quality at the ratchet | Not met | Two form bugs found on 2026-12-28, each a FIX in [issues/](../issues/) once that audit is harvested: a typed "Other" amount is ignored, so the form sends $10 (`typed-amount-is-the-amount`), and a form mistake resets the amount and the monthly choice (`form-error-keeps-choices`). [quality.toml](quality.toml) baseline is 0 |
| PH-405 WEB rules pass on production | Not met | [page-review.md](../issues/page-review.md) |
| PH-406 a rollback done or rehearsed | Not met | [rehearse-rollback.md](../issues/rehearse-rollback.md) |
| PH-407 in-app feedback and support inbox on our endpoint | Not met | [feedback-and-support.md](../issues/feedback-and-support.md) |

## Promotion gates

Only a `product` can be promoted to its own domain, so G1 (mission), G3
(traction), G4 (revenue) and G14 (its own domain and name) don't apply to
the shared-plane portal. The rest hold it to the same bar as a top-tier
product:

| Gate | Status | Evidence or issue |
| --- | --- | --- |
| G2 requirements Jim approved | Not met | [requirements-and-evals.md](../issues/requirements-and-evals.md) |
| G5 cost and free tiers | Met | As PH-307 |
| G6 watched, 99.5% uptime, no open incident | Not met | As PH-402 |
| G7 musts green, 80% eval coverage, no open FIX | Not met | As PH-302 and PH-404 |
| G8 threat model matches, live check, no Critical or High, secrets rotated | Not met | [threat.md](threat.md) R7 stays High; the key audit is done, [secrets-audit.md](secrets-audit.md), and the deploy token it flagged is main-only since 2026-12-13 ([runbook](../../standards/docs/runbooks/move-deploy-token-to-production.md)); Stripe two-step sign-in and team confirmed by Jim 2026-12-12; rotation row `rotate-stripe-keys` in [settings.toml](../../standards/settings.toml) |
| G9 data, independence and backups | Met | [isolation.md](isolation.md); no personal data store |
| G10 user docs | Met | As PH-303 |
| G11 support and feedback | Not met | As PH-407 |
| G12 web standard on production | Not met | As PH-405 |
| G13 CI, rollback, resources claimed | Not met | Resources are claimed by [wrangler.toml](../wrangler.toml); rollback as PH-406 |

## The gates Jim named

| Jim's ask (2026-12-09) | Where it is worked |
| --- | --- |
| Threat modeling and a detailed risk assessment | Done: [threat.md](threat.md) and [threat.toml](threat.toml), 2026-12-12 |
| Audit of the banking secrets | Done: [secrets-audit.md](secrets-audit.md), 2026-12-12; one follow-up as in G8 |
| Monitoring that catches and alerts on malicious actors | [watch-for-abuse.md](../issues/watch-for-abuse.md) |
| User-experience tweaks and a standards review of the page | [page-review.md](../issues/page-review.md) |
| A tax professional confirms no sales tax on sponsorships | [HUM task](../../issues/human/confirm-sponsorship-sales-tax.md) |
