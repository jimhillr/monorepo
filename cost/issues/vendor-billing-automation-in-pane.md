---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-03
---

Replace the manual payment-method check with automated Rust billing collection that pulls payment-method presence, current costs/spend, and configured budgets/spend limits from every vendor in the tech radar and surfaces them on pane's Money page (Jim, 2026-12-03).

## Scope

Drive the vendor list directly from [`standards/radar/radar.json`](../../standards/radar/radar.json) (and [`standards/docs/free-tiers.md`](../../standards/docs/free-tiers.md)) so every active vendor — Cloudflare, GitHub, PostHog, Auth0, RapidAPI, Squarespace, Claude/Anthropic, GitLab (once added per [`gitlab-ci-minutes-limit.md`](gitlab-ci-minutes-limit.md)), and any new Adopt/Trial vendor added later (`RAD-007`) — is automatically covered.

For every vendor, collect and report three signals:

1. **Payment method on file:** whether any payment method / card is attached (boolean or count only — never print, log, or store card numbers, addresses, or billing-portal URLs).
2. **Current costs / spend:** month-to-date spend and/or recent invoices or charges.
3. **Configured budgets / spend limits:** configured vendor budgets and hard-stop limits (for example, GitHub's $0 Actions budget with stop-usage on, plus monthly vendor caps from `radar.json` and vendor APIs where exposed).

## Automated collector (Rust)

- Extend the job engine's billing check ([`billing.rs`](../../operate/job_engine/src/billing.rs)), which reads Cloudflare daily.
- GitHub and PostHog are checked by hand since 2026-12-29 ([cost decision 0002](../docs/decisions/0002-vendor-budgets.md#amendment-2026-12-29-only-cloudflares-bill-is-read-daily)): report both as `no-api`, not `unverified`.
- Put in its report timestamp, per-vendor entries for all three signals, and an explicit status for each signal:
  - `verified`: confirmed via a read-only vendor API call (pass or alert/violation).
  - `no-api`: vendor does not expose a read API for this signal (e.g., personal GitHub card/Actions budget, Auth0 plan, RapidAPI billing, Squarespace billing, claude.ai billing).
  - `unverified`: API exists but read-only credential is not yet configured (link the relevant credential setup runbook).
  - `error`: API call failed or returned unexpected data.
- Never silently hide unverified or `no-api` signals and never fake green; include each vendor's `standards/settings.toml` check ID and a link to the fallback manual runbook ([`standards/docs/runbooks/payment-method-check.md`](../../standards/docs/runbooks/payment-method-check.md)).

## Surfacing in pane

- Done 2026-12-23 for the daily check: the `pane` Worker serves the job engine's `billing-check` report at `GET /api/v1/jobs/billing-check` and the Money page lists it. Extend that report rather than adding a route.
- Render a per-vendor Billing Status table on `pane`'s Money page showing **Payment method**, **Current spend**, and **Budgets / limits** for every vendor, with distinct visual states for `verified` (ok vs. alert), `unverified`, `no-api`, and `error`, plus direct links to the fallback manual runbook when a signal cannot be read by API.
- Align with [`cost/docs/plans/2026-11-cost-tracking.md`](../docs/plans/2026-11-cost-tracking.md) so actual spend, budgets, and overrun switches live in one view.

## Done when

- The billing check has unit tests covering clean, violation, missing-credential, `no-api`, error, and no-secret/card-leak cases.
- `pane` renders all three per-vendor signals with explicit verification states and fallback runbook links on the Money page, covered by tests.
- [`standards/docs/free-tiers.md`](../../standards/docs/free-tiers.md) and [`standards/docs/runbooks/payment-method-check.md`](../../standards/docs/runbooks/payment-method-check.md) are updated to match.

