---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 50
added: 2026-12-07
---

Put `STRIPE_PORTAL_KEY` (and `STRIPE_PORTAL_TEST_KEY` on a test deploy) on the Worker without anyone pasting it: a `workflow_dispatch` workflow in the `infra-credentials` environment (Jim's second approval each run, decision 0010) that pipes the environment secret into `wrangler secret put STRIPE_PORTAL_KEY` for `jimhillr-sponsor`, like tofu_state's deploy. Waits on Jim's [restricted keys](../../standards/docs/runbooks/make-stripe-restricted-keys.md). Then try a test-mode checkout end to end with a Stripe test card, re-record pay/stripe's fixtures from it, and flip `stripe` to `on` in [seats.toml](../seats.toml) by PR. $0.
