# Open the Stripe account for the sponsorship portal

- **Kind:** one-time
- **Status:** open ([issues/human/open-stripe-account.md](../../../issues/human/open-stripe-account.md))
- **Time:** about 20 minutes, plus Stripe's review (usually minutes, can
  take a day or two)
- **Cost:** $0. No monthly fee and no card on file. Stripe takes 2.9% +
  30¢ from each US card payment (1.5% more for a non-US card, 1% more if
  the currency is converted) and $15 for a dispute, refunded if we win.
  Fees come only out of money received.

## What it's for

The sponsorship portal ([cost decision 0001](../../../cost/docs/decisions/0001-sponsorship-portal-and-payments.md),
[plan](../../../cost/docs/plans/2026-12-sponsorship-portal.md)) sends
people to Stripe's hosted checkout to support the app they use. Until a
Stripe account exists, no one can pay us: the portal can be built and
tested, but not turned on.

## Why a person

Opening a payment account needs your identity, your tax number and your
bank account, checked by Stripe. No API or agent can do it, and an agent
must never hold a credential that can move money.

## Before you start

- Your SSN, or the project EIN if
  [the EIN and project bank account](open-project-bank-account-and-ein.md)
  exist by then. Starting on your personal details is fine (decision 0016,
  amended 2026-12-05: revenue paid to you personally is booked as such and
  reconciled once the EIN exists). You can switch the payout account and
  tax details to the EIN later in Stripe's settings.
- The bank account payouts should go to: the project account if it
  exists, else your personal account.

## Steps

Stripe moves its menus now and then, so each step links straight to its
page. If a link doesn't open the right page, press `/` in the dashboard
and type the setting's name.

1. Go to <https://dashboard.stripe.com/register> and sign up with your
   own email. Turn on two-step sign-in (a passkey or an authenticator app)
   when it asks, and save the backup code with your other recovery codes.
2. **Activate payments** (the "Activate payments" banner on
   <https://dashboard.stripe.com>):
   - **Type of business:** Individual / sole proprietorship.
   - **Industry:** Software (or "Software as a service").
   - **Website:** `https://jimhillr.com`.
   - **Product description** (Stripe reads this when it reviews the
     account; it matters, see the note below):
     > Free software apps (for example Bear Down and Cookbook at
     > jimhillr.com). People who use an app can sponsor it, one time or
     > monthly, through our own page, to support the app they use. A
     > sponsorship unlocks nothing and skipping it locks nothing. It is not
     > a charitable donation, and we sell no goods.
   - **Statement descriptor:** `JIMHILLR APPS` (shown on card statements;
     5 to 22 characters). **Shortened descriptor:** `JIMHILLR`.
   - **Support email and phone:** what you want people to see on their
     receipts.
   - **Bank account for payouts:** the account from "Before you start".
3. **No card on file, no paid add-ons.** <https://dashboard.stripe.com/settings/billing> should show no
   subscription or plan of ours. Don't turn on Stripe Tax, Managed
   Payments, Radar for Fraud Teams, a Billing Scale plan or any other paid
   product. Monthly sponsorships use Stripe Billing on its pay-as-you-go
   rate, 0.7% of each monthly payment (7 cents on $10), taken from the
   payment like the card fee; that needs nothing turned on.
4. **Radar:** leave the default rules on (included in the fee).
5. **Payouts:** <https://dashboard.stripe.com/settings/payouts>: Stripe's
   default, daily automatic payouts, is fine; nothing to change.
6. **Customer emails:** <https://dashboard.stripe.com/settings/emails>:
   turn on "Successful
   payments" so supporters get a receipt from Stripe (we never email
   them ourselves).
7. **Let monthly sponsors cancel themselves.**
   <https://dashboard.stripe.com/settings/billing/portal>: turn it on (included in Billing, no fee), allow
   "Cancel subscriptions" and "Update payment methods", nothing else; then on
   <https://dashboard.stripe.com/settings/billing/automatic> include the
   customer portal link in emails. The portal's thank-you page and user guide tell
   people to cancel from that link. Don't add a custom domain to it ($10 a
   month).
8. Reply "done" in any thread, with the account's display name. Don't send
   the account ID, keys or any screenshot with your tax or bank details.

**Why "sponsor", never "donation".** Stripe's rules (its help page
"Requirements for accepting tips or donations") allow a payment for a good
or service provided (its "tip" case), and a donation only for a specific
charitable purpose. Sponsoring a free app the person uses is support for a
service provided, so we call it a **sponsorship** everywhere people see it
(Jim, 2026-12-07: "Can we use language like sponsor rather than tip?"),
and the description above tells Stripe what it is. It is never called a
donation, and never presented as charity or tax-deductible. GitHub
Sponsors itself pays individual developers through Stripe accounts.

If Stripe still refuses the account, stop and tell an agent: Polar, the second seat in decision 0001, accepts donations and
becomes the first seat instead (5% + 50¢ a payment).

## Where secrets go

None in this runbook. The keys come next, in
[Make the Stripe restricted keys](make-stripe-restricted-keys.md). Never
make a standard (secret) key for us; never paste a key into a chat.

## Verify

The Stripe dashboard home page shows the account as activated with
payouts enabled and no outstanding requirements. An agent then deletes
`issues/human/open-stripe-account.md` and the keys runbook is next.

## Undo or rotate

To close it: <https://dashboard.stripe.com/settings/account> > Close account (only once no
payment is pending). To move it to the EIN and project bank account:
<https://dashboard.stripe.com/settings/account> (business and tax
details), then <https://dashboard.stripe.com/settings/payouts> > change
bank account.
