---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Sponsorship portal / Phase 1: Stripe and the pay libraries"
order: 10
added: 2026-12-06
---

Once Jim accepts [cost decision 0001](../docs/decisions/0001-sponsorship-portal-and-payments.md): re-check every fee and term in the [plan's comparison](../docs/plans/2026-12-sponsorship-portal.md#payment-platforms-compared) on the vendors' own pages (Stripe, Polar, BTCPay, Coinbase CDP), including whether Stripe accepts sponsorships with no perks for a sole proprietor; if it doesn't, stop and ask Jim about Polar first. Then write, with `chores new-human-task` and runbooks in standards/docs/runbooks/: open the Stripe account (EIN or personal per decision 0016, payout account, no card on file, Radar default, statement descriptor), and make the two restricted keys (portal: Checkout Sessions write and Prices read; money run: read-only charges and balance transactions) straight into `infra-credentials`. Add Stripe to the tech radar (`standards/radar/radar.json`) with a billing settings check, its entry in `standards/settings.toml`, and update row 16 of reliability/docs/vendors.md to `on`. $0.
