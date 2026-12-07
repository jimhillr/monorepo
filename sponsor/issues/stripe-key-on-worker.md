---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 50
added: 2026-12-07
---

Turn the Stripe seat on. Once `jimhillr-sponsor` is deployed, ask Jim to put his test restricted key (made 2026-12-07, held in his password manager) on the Worker as the secret `STRIPE_PORTAL_KEY`, by the [keys runbook](../../standards/docs/runbooks/make-stripe-restricted-keys.md#the-portal-key-now). Then land a PR flipping `stripe` to `on` in [seats.toml](../seats.toml), try a checkout with Stripe's test card, check the session's `app` and `placement` metadata in Stripe's test dashboard with Jim, re-record `pay/stripe`'s fixtures from real test responses, and ask Jim to swap in the live key. $0.
