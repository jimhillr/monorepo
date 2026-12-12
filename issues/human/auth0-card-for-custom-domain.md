---
id: HUM-E6PV
added: 2026-12-12
unblocks: account.jimhillr.com and the www-styled sign-in page
runbook: standards/docs/runbooks/auth0-card-for-custom-domain.md
---

## Requirement

Add a payment card in the Auth0 dashboard (Branding > Custom Domains) so the free tenant can add the custom domain account.jimhillr.com. Auth0 only verifies the card and doesn't charge it. This unblocks the infra apply that creates the custom domain, and after it the sign-in page template in the jimhillr look.

## Why it can't be automated

Auth0 asks for the card in its dashboard, and a payment card is Jim's alone to add (cost decision 0002): no API or OpenTofu resource adds one, and agents never put a card on any vendor.

## Runbook

[Put a card on file in Auth0 for the sign-in domain](../../standards/docs/runbooks/auth0-card-for-custom-domain.md)
