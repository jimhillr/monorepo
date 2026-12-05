---
added: 2026-11-27
unblocks: moving GitHub Sponsors payouts off your personal account (decision 0012 phase 2) and public reconciliation of the financial ledger
runbook: standards/docs/runbooks/open-project-bank-account-and-ein.md
---

## Requirement

Get a free EIN from the IRS as a sole proprietor and open a separate free checking account used only for project money at your own bank or credit union. GitHub Sponsors starts on your personal account first (Jim, 2026-12-05); once this account exists, switch the Sponsors payout account and W-9 to it, and an agent books an offset that settles the sponsorship money you held against the costs you paid. See standards/docs/decisions/0016-holding-and-handling-money.md.

## Why it can't be automated

Getting an EIN and opening a bank account need your identity, signature and identity checks with the IRS and a bank; no API or agent can do them, and an agent must never hold a credential that can move money.

## Runbook

[Get a free EIN and open a separate free account for project money](../../standards/docs/runbooks/open-project-bank-account-and-ein.md)
