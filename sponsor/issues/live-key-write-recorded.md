---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 48
added: 2026-12-19
---

From the [secrets actor's decision-drift audit](../docs/audits/2026-12-19-secrets-decision-drift.md) (finding 3). [Secrets decision 0004](../../secrets/docs/decisions/0004-mint-and-approve-in-pane.md) (accepted 2026-12-12) says every value a person writes, root credentials included, is approved in pane and logged by the broker, and a write outside pane is detected and treated as leaked unless it is a recorded break-glass write approved after the fact (points 2 to 4). None of that exists yet ([mint-in-pane-1](../../secrets/issues/mint-in-pane-1-change-log.md) to [-3](../../secrets/issues/mint-in-pane-3-every-write-through-pane.md) are open), and [stripe-key-on-worker.md](stripe-key-on-worker.md) and the [keys runbook](../../standards/docs/runbooks/make-stripe-restricted-keys.md#the-portal-key-now) still have Jim paste the live key in the Cloudflare dashboard with no record, so once the daily live audit lands the live key would read as an unapproved write. Ask Jim one question: wait for mint-in-pane phase 3, or (recommended, since phase 3 is several PRs away) make the live key by the runbook and record it now as a break-glass write: date, key name and Stripe key name, never a value, in [secrets-audit.md](../docs/secrets-audit.md), carried into the broker's change log when phase 1 lands. Update stripe-key-on-worker.md and the runbook's portal key step to say which. $0.
