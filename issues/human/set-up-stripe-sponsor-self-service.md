---
id: HUM-557F
project: sponsor
added: 2026-12-12
unblocks: the live Stripe key for the sponsor portal (sponsor/issues/top-tier-gates-before-live-key.md)
runbook: standards/docs/runbooks/set-up-stripe-sponsor-self-service.md
---

## Requirement

In the Stripe dashboard (test mode first, then live), make every promise the sponsor pages make true: Stripe emails a receipt for every payment and every monthly renewal; the customer portal is on and cancels a subscription at once; receipts carry the Manage subscription link; and the public support email on receipts is an inbox Jim reads. Then run one test-mode monthly sponsorship, cancel it from the receipt link, and refund a one-time test payment. Risk R3 in sponsor/docs/threat.md is High until this is done, and the live Stripe key waits for it.

## Why it can't be automated

Stripe's email settings and public business details have no API an agent may use, and agents never write to Stripe by hand (risk decision 0003). The customer portal's settings could later move into the infra stripe stack (infra/issues/stripe-stack.md), which doesn't exist yet.

## Runbook

[Let sponsors cancel and get help on their own in Stripe](../../standards/docs/runbooks/set-up-stripe-sponsor-self-service.md)
