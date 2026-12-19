---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 45
added: 2026-12-09
---

Take the sponsor portal through every gate a top-tier app needs before the live Stripe key is made. Jim, 2026-12-09, after the test-mode checkout on the restyled page succeeded: "Before we turn on the real thing, we should ensure our sponsor page goes through all the promotion gates required to be a top tier application, including threat modeling, a detailed risk assessment, and everything is up to standards. There are some tweeks in the user experience that we should also consider. We also should audit our secret handling to ensure the banking secrets are properly safe and secret and there are no known threat vectors. We also need monitoring to ensure malicious actors are caught and alerted. We have to do our due diligence on this. Backlog this item to work on once we get a new batch of credits." <!-- spellchecker:disable-line -->

Done when, each with evidence in the PR that closes it. Progress, gate by gate, is in [live-readiness.md](../docs/live-readiness.md); the threat model and risk assessment are done ([threat.md](../docs/threat.md), 2026-12-12), and each open gate is its own issue:

- Every phase gate up to `live` (PH-1xx to PH-4xx) and the promotion gates in [product-lifecycle.md](../../standards/docs/product-lifecycle.md) are met or N/A, with no `needs-human` gate left open: the rows of [live-readiness.md](../docs/live-readiness.md).
- No open Critical or High risk in [threat.md](../docs/threat.md) (R3, R4 and R7 were High on 2026-12-12).
- The Stripe key audit is done ([secrets-audit.md](../docs/secrets-audit.md), 2026-12-12). The deploy token it flagged is main-only since 2026-12-13 ([runbook](../../standards/docs/runbooks/move-deploy-token-to-production.md)) (Jim confirmed Stripe two-step sign-in and a team of one).
- Monitoring that catches and alerts on malicious use: [watch-for-abuse.md](watch-for-abuse.md).
- A tax professional confirms no sales tax or VAT on perk-free sponsorships: [HUM-RN07](../../issues/human/confirm-sponsorship-sales-tax.md).
- Sponsors can cancel and get help on their own: [HUM-557F](../../issues/human/set-up-stripe-sponsor-self-service.md).
- The user-experience tweaks Jim wants, asked one at a time, and the standards review of the page: [page-review.md](page-review.md).

The live key ([stripe-key-on-worker.md](stripe-key-on-worker.md)) stays blocked until this closes and Jim signs off.
