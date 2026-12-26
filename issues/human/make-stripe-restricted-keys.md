---
id: HUM-4042
project: sponsor
added: 2026-12-07
unblocks: the sponsorship portal taking its first payment (phase 2), then booking attributed revenue
runbook: standards/docs/runbooks/make-stripe-restricted-keys.md
---

## Requirement

Make the Stripe restricted keys one at a time, when the job that holds each exists, and put each only where that job reads it. Now: the portal key (Checkout Sessions write only), test mode first, as the Worker secret STRIPE_PORTAL_KEY on jimhillr-sponsor once it is deployed, created and pasted in one sitting and kept nowhere else (Jim, 2026-12-07); then the live one the same way, but only once Jim is happy with the testing and the sponsor page (Jim, 2026-12-08: "I am not going to make production keys until we are happy with the testing and the sponsor page"). Later, when asked: the money run's read-only key and the infra stripe stack's keys. None can refund or pay out.

## Why it can't be automated

Stripe has no API that creates API keys, so the first key must be made in its dashboard by the account owner; agents never hold or approve credentials (decisions 0010 and 0011).

## Runbook

[Make the Stripe restricted keys for the portal and the money run](../../standards/docs/runbooks/make-stripe-restricted-keys.md)
