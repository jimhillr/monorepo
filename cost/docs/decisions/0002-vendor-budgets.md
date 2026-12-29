# cost 0002. Each vendor is free with no card, or billed within a checked budget

- Status: Proposed
- Decided by: Jim (on merging the pull request that adds this record)
- Date: 2026-12-09
- Asked by: Jim (project thread, 2026-12-09: "I think going forward we
  don't necessarily need to have a free tier as long as we have the ability
  to checking billing and ensure it's within budget. So basically for each
  vendor we are either in free tier without a credit card attached or we
  have billing automation that tracks what we pay and go red if we are over
  budget for that vendor. I suppose we need to set up budgets for vendors
  then")
- Budgets: [cost/budgets/](../../budgets/README.md), one file per vendor
- Amended: 2026-12-29, [only Cloudflare's bill is read daily](#amendment-2026-12-29-only-cloudflares-bill-is-read-daily)
- Check: the job engine's daily billing check
  ([`billing.rs`](../../../operate/job_engine/src/billing.rs))
- Replaces: "Free tiers only" in [cost/AGENTS.md](../../AGENTS.md) and
  rules 1 and 5 of [free-tiers.md](../../../standards/docs/free-tiers.md)
  (Jim, 2026-11-26): "never add a payment method" becomes "never add one
  without a budget"

## Context

Since 2026-11-26 every service had to stay on its free plan with no
payment method, and the daily Billing check failed on any card. On
2026-12-08 Jim was asked to add a card to Cloudflare to turn on R2 for
encrypted backups ([HUM-67BQ](../../../standards/docs/runbooks/turn-on-r2.md)), as
Cloudflare only enables R2 once a card is on file. The check has failed
every day since with "Cloudflare: 1 payment method(s) on file", although
the account's only subscriptions (`beta_analytics_engine_api`,
`teams_free`) cost $0. The rule was blocking something we chose on
purpose, and a red that is always red stops meaning anything.

Some vendors also already bill with no check at all: Claude Code ($25 a
month), Porkbun and Squarespace domain renewals. They were exceptions in
prose, not budgets a check could hold.

## Decision

1. **Two modes per vendor.** Every vendor account is either:
   - `free`: on its free plan with **no payment method on file**. Any
     card, paid plan or charge is red, as before.
   - `billed`: a payment method is allowed, **and** billing automation
     reads what the vendor actually billed in the budget's period (month
     or year, UTC) and goes **red when it is over the vendor's budget**,
     yellow from 80%.
2. **One budget file per vendor** in [cost/budgets/](../../budgets/README.md)
   (mode, US dollars, period, the API check that reads it, status). A
   vendor with no file is `free`. Budgets are limits, not spend, so they
   never go in the financial ledger.
3. **Only Jim moves a vendor to `billed` or raises a budget**, in a
   `needs-human` PR that changes its file. No agent, workflow or script
   adds a card, turns on a paid plan or raises a spending limit, as
   before; the change is that Jim may, once the vendor has a budget.
4. **A billed vendor needs automation.** Where the vendor has a billing
   read API, the Billing check reads it with a read-only credential.
   Cloudflare does now: its billing history this period and its
   subscriptions' committed price are each held to the budget, with the
   existing Billing Read token. A billed vendor with no API (Claude Code,
   Porkbun, Squarespace today) is **unverified**: the check shows it yellow
   and names it, Jim's settings check covers it, and
   [vendor-budgets-without-billing-api](../../issues/vendor-budgets-without-billing-api.md)
   is how it gets real automation. A new vendor can't start `billed`
   without an API check.
5. **The rest of the free-tier rules stay.** Usage budgets in
   `standards/radar/limits.toml`, the guards in `free-tiers.sh`, "stop,
   don't pay" when an allowance runs out, and the radar's per-technology
   budgets are unchanged. A billed vendor's free allowances are still the
   budget for usage; the money budget only catches what slips past them.

### Proposed starting budgets

Jim approves these by merging, or edits a file on the PR.

| Vendor | Mode | Budget | Checked by | Why this number |
| --- | --- | --- | --- | --- |
| Cloudflare | billed | $5 a month | API (Billing Read) | Card on file for R2 backups. Expected spend $0 (R2 inside its free 10 GB, Workers Free). $5 is Workers Paid's price, so anything bigger is red. |
| Claude Code | billed | $25 a month | none yet (unverified) | Jim's budget since 2026-11-26. |
| Porkbun | billed | $40 a year | none yet (unverified) | Domain renewals, about $11.81 a year per .com, with room for one more. |
| Squarespace | billed | $60 a year | none yet (unverified) | Jim's existing domain renewals; placeholder until Jim confirms the real total. |
| GitHub | free | $0 | API once `GITHUB_BILLING_READ_TOKEN` exists | Public repo, standard runners, Actions budget $0. |
| PostHog | free | $0 | API | Free plan; a card starts pay-as-you-go. |
| Auth0 | free | $0 | Jim's settings check | No billing API. |
| RapidAPI (Zillow data) | free | $0 | Jim's settings check | Free plan only (cost/AGENTS.md). |
| Stripe | free | $0 | Jim's settings check | No card; fees come only out of money received. |

Total: about $33 a month at most, $30 of it already paid today.

## Options

| Option | Money a month | Effort | Fits Jim's ask? |
| --- | --- | --- | --- |
| **A. Free-or-budgeted per vendor, budget files, existing check extended (recommended)** | $0 more; budgets cap the possible spend at about $33 | 1 session now; no-API automation backlogged | Yes |
| B. Keep free tiers only and remove the Cloudflare card | $0 | Jim removes the card; backups lose R2 | No, and it undoes HUM-67BQ |
| C. Budgets in `radar.json` per blip instead of per vendor | $0 | Same, but Cloudflare's one bill is split over five blips | Partly: a bill is per account, not per blip |
| D. Vendors' own spending caps only (no check) | $0 | Jim sets caps in each dashboard | No: nothing goes red, and most vendors have no cap |

## Consequences

- The Billing check passes for Cloudflare again: a card is allowed, and
  the current $0 is within its $5 budget.
- [free-tiers.md](../../../standards/docs/free-tiers.md), cost/AGENTS.md,
  the root AGENTS.md pointer, the payment method runbook and the
  `cloudflare-billing` settings check say "free with no card, or billed
  within a checked budget".
- The Billing check's run summary lists every budget file, so there is no
  hand-kept table to drift.
- Moving the check into Rust and onto pane's Money page stays in
  [vendor-billing-automation-in-pane](../../issues/vendor-billing-automation-in-pane.md).

## Downsides

- Cloudflare's billing history shows charges once invoiced, so usage
  billed at the end of a month shows up then, not as it accrues. The
  daily usage check against free allowances is still the early warning.
- Three billed vendors have no automation yet, so until the issue is done
  the rule is met only by Jim's settings checks for them.
- A card on file means a runaway could bill before the next daily run;
  the budget turns it red within a day, it doesn't stop it. Vendor-side
  caps (a Cloudflare billing notification, GitHub's $0 Actions budget)
  remain worth setting.

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (9 vendors with budgets) | At most about $33 (budgets); about $30 actual today | Unchanged: Workers Free 100,000 requests a day, account-wide | 1 session now; about 2 for the backlogged no-API automation |
| 5x (more projects on the same vendors) | Budgets grow only by Jim's PRs; likely Cloudflare to Workers Paid ($5) first | Workers requests and D1 rows; a billed Cloudflare would turn them into money, held by its budget | A budget file per new vendor |
| 100x | Promoted products have their own accounts and budget files (products are separate companies) | Per product account | Same per vendor; the check is one API call set per vendor |

## Amendment 2026-12-29: only Cloudflare's bill is read daily

Proposed by an agent; Jim decides by approving the pull request that adds
this section.

The daily check moved from GitHub Actions to our own job engine, where each
job holds its own minted key. Infra Mint can't make GitHub's or PostHog's:
a person has to make and roll each one. So the check now reads only
Cloudflare, our one vendor with a card and a billing API.

- **GitHub** was never read: its token was never made. Its card and $0
  Actions budget stay a check by hand every 30 days
  (`github-actions-budget`).
- **PostHog** was read daily. It is on the free plan with no card, so it
  can't bill. A yearly check by hand (`posthog-billing`) now confirms that.
- **What we lose:** a card added to PostHog by mistake could go unnoticed
  for up to a year instead of a day. Only Jim can add one.
- **To undo it:** put the read back in `billing.rs` with a key Jim makes.
  The old PostHog key still exists until
  [its to-do](../../../infra/issues/retire-billing-read-credentials.md)
  is done.

| Option | Money | Keys a person makes and rolls |
| --- | --- | --- |
| **Read Cloudflare only (chosen)** | $0 | none |
| Read all three on the job engine | $0 | two, yearly and every 180 days |
