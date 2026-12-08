---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 50
added: 2026-12-07
---

Finish turning Stripe on. The seat is `on` in [seats.toml](../seats.toml) (2026-12-08) and Jim was asked for the test key by the [keys runbook](../../standards/docs/runbooks/make-stripe-restricted-keys.md#the-portal-key-now). Once he says it is set, try a checkout with Stripe's test card, check the session's `app` and `placement` metadata in Stripe's test dashboard with Jim, re-record `pay/stripe`'s fixtures from real test responses, and ask Jim to swap in the live key. $0.
