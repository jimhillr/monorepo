# Check there is no payment method

- **Kind:** recurring, every 30 days
- **Status:** fallback runbook — the standalone human task was replaced on
  2026-12-03 by the automation TODO
  ([`cost/issues/vendor-billing-automation-in-pane.md`](../../../cost/issues/vendor-billing-automation-in-pane.md));
  the `*-billing` and `*-budget` settings checks in
  `standards/settings.toml` remain the manual fallback for vendors with no
  billing read API
- **Time:** about 4 minutes
- **Cost:** $0; it's what keeps everything at $0

## What it's for

Every vendor is either `free` with no card on file, or `billed` within the
budget in its file in [cost/budgets/](../../../cost/budgets/README.md)
([cost decision 0002](../../../cost/docs/decisions/0002-vendor-budgets.md)).
With no card on file a vendor can't bill; a card turns on pay-as-you-go,
so it is allowed only for a `billed` vendor.

## Why a person

Our job engine reads Cloudflare's payment methods, subscriptions and
charges every day. The rest needs a person, because no API shows it or it
isn't worth a standing key: a personal GitHub account's card and Actions
budget, PostHog's plan, Auth0's plan, RapidAPI billing, Squarespace billing
and claude.ai billing ([free-tiers.md](../free-tiers.md#billing-checks)).

## Before you start

- Signed in to GitHub, Auth0, RapidAPI, Squarespace and claude.ai.
- Open pane.jimhillr.com > Money > Vendor billing. Cloudflare is checked
  there, so do step 2 only if it says "Not checked" or "Needs a look".

## Steps

1. GitHub: github.com/settings/billing > Payment information shows no card;
   Budgets and alerts shows an Actions budget of $0 with "Stop usage" on.
2. Cloudflare, only if not checked: dash.cloudflare.com > Manage Account > Billing shows
   this month's charges within the budget in `cost/budgets/cloudflare.toml`
   (the card is expected).
3. Auth0: manage.auth0.com > Settings > Subscription shows Free and no
   card.
4. PostHog: Settings >
   Organization > Billing shows the free plan, no card and no subscription.
5. RapidAPI: rapidapi.com > My Apps > Billing shows the free Zillow plan
   and no card.
6. Claude: claude.ai > Settings > Billing: Claude Code spend this month is
   within the budget in `cost/budgets/claude-code.toml` and no extra usage is on.
7. Squarespace: account.squarespace.com > Billing shows only your existing
   domain renewals, and no new domain, paid plan or add-on since last time,
   within the budget in `cost/budgets/squarespace.toml` (reply with the
   real yearly total if it differs).
8. Porkbun: porkbun.com > Billing shows only domain renewals, within the
   budget in `cost/budgets/porkbun.toml`.

## Where secrets go

None.

## Verify

Reply "ok", or what you found. An agent records it and files a fix if
something is wrong.

## Undo or rotate

If a card was added, remove it on that page and reply with what was
charged, if anything.
