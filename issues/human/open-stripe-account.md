---
added: 2026-12-07
unblocks: the sponsorship portal taking its first payment (cost decision 0001, phase 2)
runbook: standards/docs/runbooks/open-stripe-account.md
---

## Requirement

Open a Stripe account in your own name as a sole proprietor (or under the project EIN if it exists by then), with a payout bank account, no card on file, Radar on its defaults and the statement descriptor JIMHILLR APPS. Describe the business as free software apps whose users can sponsor an app they use; a sponsorship unlocks nothing and is not a charitable donation. This is the first step of the sponsorship portal (cost decision 0001): without it no one can pay us.

## Why it can't be automated

Opening a payment account needs your identity, tax details and bank account, checked by Stripe; no API or agent can do that, and an agent must never hold a credential that can move money.

## Runbook

[Open the Stripe account for the sponsorship portal](../../standards/docs/runbooks/open-stripe-account.md)
