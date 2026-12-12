---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 45
added: 2026-12-09
---

Take the sponsor portal through every gate a top-tier app needs before the live Stripe key is made. Jim, 2026-12-09, after the test-mode checkout on the restyled page succeeded: "Before we turn on the real thing, we should ensure our sponsor page goes through all the promotion gates required to be a top tier application, including threat modeling, a detailed risk assessment, and everything is up to standards. There are some tweeks in the user experience that we should also consider. We also should audit our secret handling to ensure the banking secrets are properly safe and secret and there are no known threat vectors. We also need monitoring to ensure malicious actors are caught and alerted. We have to do our due diligence on this. Backlog this item to work on once we get a new batch of credits." <!-- spellchecker:disable-line -->

Done when, each with evidence in the PR that closes it:

- Every phase gate up to `live` (PH-1xx to PH-4xx) and the promotion gates in [product-lifecycle.md](../../standards/docs/product-lifecycle.md) are met or have an issue file, with no `needs-human` gate left open.
- A full threat model of the Worker, `/go`, Stripe checkout and the key in [docs/threat.toml](../docs/threat.toml), building on [threat-surface-sponsor-worker.md](threat-surface-sponsor-worker.md), and a detailed risk assessment for end users (card data, fraud, card testing on `/go`, spoofed metadata, phishing lookalike pages), with no open Critical or High finding.
- An audit of how the Stripe ("banking") keys are made, stored, scoped, used and rotated against [secrets/AGENTS.md](../../secrets/AGENTS.md) and the [keys runbook](../../standards/docs/runbooks/make-stripe-restricted-keys.md), listing every threat vector and its control; [portal-key-is-a-secret-check.md](portal-key-is-a-secret-check.md) lands as part of it.
- Monitoring that catches and alerts on malicious use (rate-limit hits and card-testing bursts on `/go`, failed or disputed payments, Stripe Radar events, key errors) through the operate project's paging (PH-402).
- A tax professional confirms that sponsorships with no perk need no sales tax or VAT collection, so Stripe Tax stays off ([cost 0001 amendment, 2026-12-12](../../cost/docs/decisions/0001-sponsorship-portal-and-payments.md)); write it as a human task with its runbook when this issue is worked.
- The user-experience tweaks Jim wants, asked one at a time, plus a review of the page against the standards (WEB rules, user docs, spelling).

The live key ([stripe-key-on-worker.md](stripe-key-on-worker.md)) stays blocked until this closes. Work it when the next credit batch starts, not before.
