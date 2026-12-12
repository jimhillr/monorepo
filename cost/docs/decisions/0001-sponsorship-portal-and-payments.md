# cost 0001. Our own sponsorship portal on Stripe, in place of GitHub Sponsors

- Status: Accepted (Jim approved PR 1245 on 2026-12-06)
- Date: 2026-12-06
- Asked by: Jim (project thread, 2026-12-06: "I am not really happy with
  our sponsorship going through GitHub ... We likely need our own
  sponsorship portal. This can be in the shared-plane ... What payment
  platform should we use", then "In general I'd like to reduce our
  dependence on GitHub as much as possible and only use it as a forge.")
- Plan: [2026-12-sponsorship-portal.md](../plans/2026-12-sponsorship-portal.md)
- Builds on: [0012](../../../standards/docs/decisions/0012-revenue-and-http-402.md)
  (revenue and HTTP 402),
  [0016](../../../standards/docs/decisions/0016-holding-and-handling-money.md)
  (holding money, GAAP books),
  [0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md)
  (tenant-scoped product data),
  [0026](../../../standards/docs/decisions/0026-project-isolation.md)
  (project isolation)
- Replaces: GitHub Sponsors as the sponsorship rail in 0012 (point 4) and
  phase 2 of the [revenue plan](../plans/2026-11-revenue-402.md)

Not legal or tax advice.

## Context

Sponsorship went live on GitHub Sponsors on 2026-12-05, with one tier per
product. It can't say which app or which link led to a gift, it makes
every app's sponsor button a GitHub link (apps never link to GitHub, Jim
2026-12-05), and Jim now wants GitHub used only as a forge. Each app also
carries its own copy of the "where the money goes" words. 0012's HTTP 402
phases had no concrete build plan, 0016 left the card processor open
("Polar when a card sale is needed"), and Bogan's payments were left to
their own decision.

## Decision

1. **One sponsorship portal of ours, in the shared plane**, at
   `sponsor.jimhillr.com` (working name; the name check runs before it
   ships). It is a stateless Rust Worker with prerendered pages, one page
   per app, built on shared-plane `pay` libraries. Its engineering reasons
   (planes rule 1): one processor account, one set of identity and tax
   checks and keys instead of one per app (cost, risk to end users), and
   one reviewed money page (user trust). A promoted product deploys its
   own copy with its own account.
2. **Attribution on every payment**: links carry `from=<placement>` (a
   closed list), the portal writes `app` and `placement` into the payment's
   metadata, and the money run books each payment, fee and refund to that
   project and placement, double entry. Money given to "all apps" splits
   equally across the listed apps by a stated cent rule. No cookies,
   trackers or personal data kept by us; funnel counts carry no
   identifiers.
3. **The money story moves to the portal**: customer words prerendered
   daily from the public ledger, stating that the app is free, that
   a sponsorship supports the whole suite of apps (Jim, 2026-12-08; see
   the amendment below), that Jim fronts costs and is paid back, the 1%
   and 1% splits, and that gifts aren't tax-deductible. No link to internal docs or
   GitHub. Each app's `/money` page shrinks to a link.
4. **Stripe is approved as a vendor and the first payment seat**
   (2.9% + 30¢ a US card, no monthly fee, no card on file). **Polar** is
   the second SaaS seat and **BTCPay Server** the self-hosted seat, both
   designed and off, behind one Rust port; pane toggles seats by PR to
   `sponsor/seats.toml`. Hosted checkout only; two Stripe restricted keys
   that can't refund or pay out, through `infra-credentials` with the
   second approval.
5. **GitHub Sponsors is wound down**: its link comes out of the apps now,
   and Jim closes the listing once the portal is live.
6. **HTTP 402** is built as the plan's technical section says: one 402
   body for every API with a `human` link to the portal, a wasm-ready
   `pay402` crate (x402 v2, MPP later), the Coinbase facilitator at
   mainnet (still gated by 0012), and card "API plans" only after a tax
   view, through a merchant of record.
7. **Bogan's cart is Bogan's own**: a link-out cart grouped by seller now;
   Stripe Connect with direct charges (each seller the merchant of record,
   $0 Connect fee to Bogan) only with demand and Jim's yes in Bogan's own
   decision record.

### Amendment: sponsorships support the whole suite (Jim, 2026-12-08)

Jim, 2026-12-08: "I am not prepared to make this claim on marketing and
sponsorship sites: `Sponsorships go only to the app you choose: its
hosting, its upkeep and its next feature.` For now sponsorships are for
the entire suite of apps." And: "you should be able to pick the app you
want to sponsor so we can track what is bringing in users and use that
in our accounting, but no guarantees for users that their money will be
spent on their app".

So the portal keeps one page per app and books every payment to the app
and link picked (attribution for tracking and accounting), but no page
promises the money is spent on that app: every page says a sponsorship
supports the whole suite. The portal's page test fails on "nothing
else", "pays only" and "goes only".

### Amendment: no sales tax on sponsorships, Stripe Tax stays off (2026-12-12)

Jim, 2026-12-10: "When we collect money via sponsorships I assume we
need to handle sales tax. Is Stripe doing that?" Not legal or tax
advice; the last point is for a tax professional.

- **Stripe does nothing about tax unless we turn on Stripe Tax.** The
  portal's checkout sets no `automatic_tax` and no tax code, so no tax
  is added, collected or filed.
- **A sponsorship with nothing in return is not a sale.** Sales tax
  (and EU or UK VAT) falls on goods and services; a voluntary payment
  that buys nothing is outside it, and it doesn't count toward a
  state's economic nexus threshold either. The portal promises nothing
  ("it unlocks nothing"), so there is nothing to tax today.
- **So Stripe Tax stays off.** It costs 0.5% of each payment (no-code)
  or $0.50 a payment (API), only where we are registered, and
  registering and filing is Tax Complete, from $90 a month on a
  one-year contract (Stripe's pricing pages, read 2026-12-12). Turned
  on for sponsorships it would charge for computing zero.
- **What changes this.** Any perk makes a sponsorship a sale: a badge,
  a listed name, early access, a feature unlock or API access. A PR
  that adds one comes back here first, and paid API plans (0012 phase
  5) go through a merchant of record or Stripe Tax with a tax
  professional's view, as the plan already says.
- **Income tax still applies.** Sponsorships are Jim's taxable income
  (Stripe reports above the 1099-K threshold), as the
  [revenue plan](../plans/2026-11-revenue-402.md) notes.
- **For a tax professional** (tracked in
  [top-tier-gates-before-live-key.md](../../../sponsor/issues/top-tier-gates-before-live-key.md)):
  confirm before the live key that sponsorships to a sole proprietor
  with no perk need no sales tax or VAT collection in any state or
  country we take cards from.

## Options

| Option | Money a month | Fees on a $10 gift | Vendor | Attribution | Fits Jim's rules? |
| --- | --- | --- | --- | --- | --- |
| **A. Our portal on Stripe, Polar and BTCPay seats (recommended)** | $0 fixed | $0.59 | Stripe (new, sign-off here) | Per app and per link | Yes |
| B. Our portal on Polar first | $0 fixed | $1.00 (5% + 50¢, new accounts) | Polar (new) | Per app and per link | Yes; dearer, can't do Bogan |
| C. Keep GitHub Sponsors | $0 | $0 | GitHub | Per tier only | **No**: GitHub beyond the forge, and apps link to GitHub |
| D. Open Source Collective | $0 fixed | $1.00 plus processing | New | None per link | Takes 10%; no attribution |
| E. Each app runs its own checkout | $0 fixed | $0.59 | Stripe, one account per app | Per app | Many accounts and tax forms; no shared money page |

Claude Code effort for A: about 10 to 12 sessions across all phases, plus
about 1 for Bogan's link-out cart.

## Consequences

- New projects: `pay` (shared-plane libraries) and `sponsor` (shared-plane
  service), each with user docs, cost and threat files, and an isolation
  guide.
- Stripe joins the tech radar and the vendor register (row 16), with a
  billing settings check; Polar and BTCPay are named seats.
- `design_system_dioxus::Support` links to the portal with a placement;
  "Sponsor on GitHub" goes.
- Bogan's open payments question is answered here at the level of the
  rail; Bogan's own record covers commission and seller terms.
- The cryptography inventory gains exceptions for hops we can't make
  post-quantum (vendor TLS, x402 and Bitcoin signatures).

## Downsides

- About 6% in fees on a $10 gift that GitHub Sponsors took no fee on.
- Stripe's terms for a sole proprietor's sponsorships must be confirmed;
  if they refuse, Polar becomes the first seat at a higher fee.
- A dispute ($15) can cost more than a small gift; bounded by a $5
  minimum, refunds on request and a dispute breaker that turns card seats
  off.
- One seat is live until phase 4; if Stripe drops the account,
  sponsorship pauses (the apps keep working).

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (27 projects, 10 apps) | $0 fixed; 2.9% + 30¢ only on gifts received | Workers Free 100,000 requests a day, account-wide; the portal adds a few hundred | About 10 to 12 sessions over all phases |
| 5x (135 projects, 50 apps) | $0 fixed; same fee share | Same; under 1% of it | A placement link per new app |
| 100x (2,700 projects, 1,000 apps) | $0 fixed; negotiated Stripe rates possible; FluxCloud about $5 to $10 if the self-hosted seat is on | The account-wide Workers cap; promoted products move to their own portal and account first | Same per app |

## Questions for Jim

One answer covers all: **accept as written** (recommended). Each point
can be overruled on the PR:

1. Stripe as a new approved vendor and the first seat ($0 fixed, 2.9% +
   30¢ a gift), or Polar first ($0 fixed, 5% + 50¢).
2. Close the GitHub Sponsors listing once the portal is live ($0), or keep
   it unlinked for developers who find it there ($0, against "GitHub only
   as a forge").
3. "All apps" gifts split equally across listed apps ($0), or booked to
   the `standards` project ($0).
4. The portal states the 1% salary and 1% for the Planet splits in one
   line each (user trust), or omits them ($0 either way).
