---
added: 2026-12-07
unblocks: the sponsorship portal's checkout (phase 2) and booking attributed revenue in the financial ledger
runbook: standards/docs/runbooks/make-stripe-restricted-keys.md
---

## Requirement

In Stripe, make five restricted keys and store each straight into its GitHub secret: STRIPE_PORTAL_TEST_KEY (test mode, Checkout Sessions write), STRIPE_PORTAL_KEY (live, Checkout Sessions write) and STRIPE_LEDGER_READ_KEY (live, read only: Charges, Balance, Disputes, Invoices) in infra-credentials, and STRIPE_INFRA_READ_KEY and STRIPE_INFRA_APPLY_KEY (Products and Prices read, and write) for the infra stripe stack. None can refund or pay out. The portal's deploy copies the portal key into its Worker; the daily money run reads the ledger key.

## Why it can't be automated

Stripe has no API that creates API keys, so the first key must be made in its dashboard by the account owner; agents never hold or approve credentials (decisions 0010 and 0011).

## Runbook

[Make the Stripe restricted keys for the portal and the money run](../../standards/docs/runbooks/make-stripe-restricted-keys.md)
