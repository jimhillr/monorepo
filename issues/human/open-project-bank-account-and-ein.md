---
id: HUM-PV35
project: cost
blocked: "waiting on Jim talking to a lawyer first (Jim, 2026-12-08)"
added: 2026-11-27
unblocks: moving sponsorship portal payouts off your personal account (cost decision 0001) and public reconciliation of the financial ledger
runbook: standards/docs/runbooks/open-project-bank-account-and-ein.md
---

## Requirement

Get a free EIN from the IRS as a sole proprietor and open a separate free checking account used only for project money at your own bank or credit union. Blocked (Jim, 2026-12-08): "I need to talk to a lawyer first." Until then, payouts from our own sponsorship portal (Stripe, [cost decision 0001](../../cost/docs/decisions/0001-sponsorship-portal-and-payments.md)) land in your personal account; once this account exists, switch the Stripe payout account and tax details to it, and an agent books an offset that settles the sponsorship money you held against the costs you paid. See [decision 0016](../../standards/docs/decisions/0016-holding-and-handling-money.md).

## Why it can't be automated

Getting an EIN and opening a bank account need your identity, signature and identity checks with the IRS and a bank; no API or agent can do them, and an agent must never hold a credential that can move money.

## Runbook

[Get a free EIN and open a separate free account for project money](../../standards/docs/runbooks/open-project-bank-account-and-ein.md)
