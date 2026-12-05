---
added: 2026-12-05
unblocks: Bear Down's sponsor link and Sponsors payouts in the financial ledger (decision 0012 phase 2)
runbook: standards/docs/runbooks/set-up-github-sponsors.md
---

## Requirement

Turn on GitHub Sponsors on your personal GitHub account, paying out to the separate project account from open-project-bank-account-and-ein, with one monthly tier per product (Bear Down first) so the financial ledger can credit each product's own revenue (promotion gate G4). Then tell the thread the sponsor page address; an agent sets it as Bear Down's SPONSOR_URL so its footer's Support note gains a sponsor link. Unblocks revenue phase 2 of decision 0012.

## Why it can't be automated

Enrolling needs your identity, two-factor sign-in, a W-9 and a bank account through Stripe Connect; GitHub has no API for it, and no agent may hold a credential that can receive or move money.

## Runbook

[Set up GitHub Sponsors for the jimhillr apps](../../standards/docs/runbooks/set-up-github-sponsors.md)
