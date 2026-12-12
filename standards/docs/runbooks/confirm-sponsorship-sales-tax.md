# Ask a tax professional whether sponsorships need sales tax

- **Kind:** one-time, before the live Stripe key; again if sponsorships
  ever come with a perk
- **Status:** open ([issues/human/confirm-sponsorship-sales-tax.md](../../../issues/human/confirm-sponsorship-sales-tax.md))
- **Time:** about 15 minutes of your time, plus the advisor's answer
- **Cost:** the advisor's fee, if any; a cost Jim pays, booked as owed
  back to him ([cost/AGENTS.md](../../../cost/AGENTS.md))

## What it's for

The [cost 0001 amendment of 2026-12-12](../../../cost/docs/decisions/0001-sponsorship-portal-and-payments.md)
concludes that a sponsorship with nothing in return is not a sale, so no
sales tax or VAT is collected and Stripe Tax (0.5% a payment) stays off.
That conclusion is not tax advice. Before the portal takes real money a
professional confirms it, so neither Jim nor sponsors are surprised by a
tax bill later.

## Why a person

Only a licensed professional can give tax advice for Jim's situation, and
agents never give legal or tax advice.

## Before you start

- The amendment linked above, to share with the advisor.
- The facts it rests on: payments go to Jim as a sole proprietor; the
  apps are free; a sponsorship unlocks nothing and skipping it locks
  nothing; sponsors may live anywhere; amounts are $5 to $1,000, one time
  or monthly, through Stripe Checkout.

## Steps

1. Send the advisor the facts above and ask two questions: (a) does
   collecting these sponsorships require registering for or collecting
   US state sales tax, or VAT or GST abroad; (b) how should they be
   reported as income.
2. Get the answer in writing (an email is enough) and keep it with your
   own tax records, not in the repo.
3. Tell an agent in the thread, with HUM-RN07, only the outcome: "no tax
   to collect", or what must change. Never the advisor's name or contact
   details.

## Where secrets go

None: this task makes no secret.

## Verify

An agent records the outcome and its date in the cost 0001 amendment and
deletes the human task. If tax is due, the agent writes issues for Stripe
Tax and the page changes, and the live key waits for them.

## Undo or rotate

None: an answer can't be undone. Ask again if the facts change (a perk,
a company account instead of Jim's).
