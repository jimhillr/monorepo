# Set up GitHub Sponsors for the jimhillr apps

- **Kind:** one-time
- **Status:** done 2026-12-05: <https://github.com/sponsors/jimhillr>, checked by the `github-sponsors-payouts` setting
- **Time:** about 30 minutes, then GitHub's review (usually days)
- **Cost:** $0. GitHub takes no fee from sponsorships paid by personal
  accounts and up to 6% from those paid by organizations
  ([revenue plan](../../../cost/docs/plans/2026-11-revenue-402.md#donation-platforms)).
  No payment method is added anywhere: Stripe Connect is a payout
  account, not a card on file.

## What it's for

Revenue phase 2 of [decision 0012](../decisions/0012-revenue-and-http-402.md).
Bear Down's footer already has a **Support Bear Down** note (from
`design_system_dioxus`'s `SupportNote`); until a sponsor page exists it
says "We don't take money yet" and asks for nothing. Once the page is
live, an agent sets Bear Down's `SPONSOR_URL` and the note gains a
**Sponsor on GitHub** link. Payouts then reach the financial ledger as
`[[revenue]]` with `source = "sponsors:..."` ([money.md](../../../cost/docs/money.md)),
and a tier per product lets each product show its own revenue, which
promotion gate G4 needs ([product lifecycle](../product-lifecycle.md)).

## Why a person

GitHub has no API to enrol. Enrolling needs your identity, two-factor
sign-in, a W-9 and a bank account through Stripe Connect, and no agent
may hold a credential that can receive or move money.

## Before you start

- Your own bank account for payouts. Jim, 2026-12-05: "Sponsors now,
  personal account" ([decision 0016](../decisions/0016-holding-and-handling-money.md),
  amended). The ledger keeps the payouts apart (below). When the project's
  own account exists ([runbook](open-project-bank-account-and-ein.md)),
  switch the payout account and W-9 to it.
- Two-factor sign-in on your GitHub account (GitHub requires it).
- Signed in to github.com as your personal account.

## Steps

1. Go to <https://github.com/sponsors>, choose **Get sponsored**, and pick
   your personal account.
2. **Profile.** Short bio: "I build free, ad-free apps such as Bear Down
   at jimhillr.com." Introduction: say the apps stay free whatever anyone
   pays, there are no ads and nothing about anyone is sold, every dollar is in the public
   ledger (link `https://github.com/jimhillr/monorepo/blob/main/cost/docs/money.md`),
   and gifts aren't tax-deductible. Feature the `monorepo` repository.
3. **Tiers.** One monthly tier per product, named for it, starting with
   **Bear Down supporter, $5 a month**, plus a one-time tier with a custom
   amount. Perks: none, or a thank-you only. Never offer data, early
   access that locks others out, ad space, or anything that ties sponsoring
   to sponsoring back (the Sponsors terms forbid "donation for donation").
4. **Payouts.** Choose **Stripe Connect** (not a fiscal host) and connect
   your personal checking account. Region must match where you live.
5. **Tax.** Fill in the **W-9** with your SSN for now; it moves to the EIN
   when the project account opens.
6. Submit for review. Leave "Feature me on github.com/sponsors" off for now.
7. When GitHub approves, tell the thread "done" with only the sponsor page
   address (`https://github.com/sponsors/<your login>`). Nothing else.

## Where secrets go

None. The Stripe sign-in, bank details, EIN and W-9 stay with GitHub,
Stripe and you, never in git, OpenTofu state, a GitHub secret or a chat.
The sponsor page address is public and goes in the code.

## Verify

- The sponsor page opens signed out and shows the tiers.
- An agent sets `SPONSOR_URL` in `bear_down/web/src/main.rs`, its PR's
  Playwright test sees the **Sponsor on GitHub** link in the footer note,
  adds a settings check for the payout account to `standards/settings.toml`,
  and deletes the human task.
- Each month's payout is entered through the pane form (decision 0012,
  answer 5) as `[[revenue]]` in the product's `docs/cost.toml`
  with `received_by = "jim"`, so the ledger holds it for the project
  ([Money Jim holds](../../../cost/docs/money.md#money-jim-holds)). Until
  the pane form exists, tell the thread the month and amount and an agent
  adds it.

## Undo or rotate

When the project account opens, change the payout account and W-9 under
**Sponsors dashboard > Settings**, and tell the thread so later payouts are
booked to the bank and an `[[offset]]` settles what you held.

Unpublish the profile under **Sponsors dashboard > Settings**, and tell the
thread so an agent sets `SPONSOR_URL` back to `None` (the note goes back to
"We don't take money yet"). Changing the payout bank is done in the same
dashboard; tell the thread so the settings check is updated.
