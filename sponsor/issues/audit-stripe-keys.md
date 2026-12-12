---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 49
added: 2026-12-12
---

Audit the Stripe ("banking") keys before the live key (Jim, 2026-12-09: "ensure the banking secrets are properly safe and secret and there are no known threat vectors"; [threat.md](../docs/threat.md) R7). Against [secrets/AGENTS.md](../../secrets/AGENTS.md), the [keys runbook](../../standards/docs/runbooks/make-stripe-restricted-keys.md) and [secret-rotation.md](../../standards/docs/secret-rotation.md), write `docs/secrets-audit.md` covering each key (portal, ledger read, infra): how it is made, where it is stored, its scope, who and what can read it (Cloudflare account members and API tokens with Workers write, old Worker versions, logs, Stripe's request log), how it is used and rotated, and every threat vector with its control. Land [portal-key-is-a-secret-check.md](portal-key-is-a-secret-check.md) with it, check the Stripe account's two-step sign-in and team members through the `stripe-account-settings` row, and write any gap as an issue. $0.
