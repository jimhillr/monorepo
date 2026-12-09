---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 50
added: 2026-12-07
---

Make the live portal key. Done so far: the seat is `on` in [seats.toml](../seats.toml), the test key is on the Worker as a Secret, and on 2026-12-08 Jim paid with the 4242 test card from Bear Down's page and saw the payment with its `app` and `placement` metadata in Stripe's test dashboard. The restyled page (PR 1359) passed a second test-mode checkout on 2026-12-09. Left: [top-tier-gates-before-live-key.md](top-tier-gates-before-live-key.md) (Jim, 2026-12-09: due diligence before "the real thing"), then only on Jim's sign-off the live key by the [keys runbook](../../standards/docs/runbooks/make-stripe-restricted-keys.md#the-portal-key-now) (Jim, 2026-12-08: "I am not going to make production keys until we are happy with the testing and the sponsor page"). Re-recording `pay/stripe`'s fixtures needs a read key, so it moves to the money run's key. $0.
