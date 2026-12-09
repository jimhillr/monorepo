---
kind: fix
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
added: 2026-12-08
---

On 2026-12-08 Jim's first test key went onto jimhillr-sponsor as a plain **Text** variable (Worker version ab43530a), and the next CI deploy replaced it: wrangler deploys replace text vars, but secrets survive. Its value is still readable in that old version, so the key was rotated. Fix: (1) in [make-stripe-restricted-keys.md](../../standards/docs/runbooks/make-stripe-restricted-keys.md), make step 1 say in bold to pick type **Secret**, never Text, and why; (2) have the sponsor deploy job read the Worker's settings after deploying and fail when `STRIPE_PORTAL_KEY` is bound as anything other than `secret_text`, by name and type only and never the value. A missing key stays fine (the portal says sponsorship opens soon). $0.
