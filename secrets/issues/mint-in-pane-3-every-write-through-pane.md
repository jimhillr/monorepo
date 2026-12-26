---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Mint and approve in pane / Phase 3: every write through pane"
order: 40
added: 2026-12-12
blocked_by: [secrets/issues/mint-in-pane-2-approvals.md]
---

Phase 3 of [secrets decision 0004](../docs/decisions/0004-mint-and-approve-in-pane.md) ([plan section 6](../docs/plans/2026-12-mint-and-approvals-in-pane.md#6-every-secret-write-goes-through-pane-jim-2026-12-12)). Jim, 2026-12-12: "every single secret that is ever written by any user need to go through an approval flow in secret management/pane and we should be able to track it. That includes root credentials."

1. pane's Write a secret page: pick a declared name and target, paste the value, encrypted in the browser with ML-KEM-768 and AES-256-GCM to secret management's key; secret management holds the ciphertext at most 30 minutes, makes the approval card, writes to the target after the passkey tap and discards both.
2. Move every runbook that has a person paste a value (Stripe keys, the GitHub App keys, GitLab service account tokens, Infra bootstrap tokens) to this page, keeping create and paste in one sitting.
3. The live audit compares each target's last-updated time with the log and opens a FIX, with an alert, for an unapproved write; its runbook rotates through pane.
4. A break-glass runbook for writes secret management can't make (its own first Secrets Store token, a secrets outage), recorded in pane afterwards as `break-glass`.
5. A `recorded` entry for rotations outside our reach (Bitwarden recovery codes).

Done when a month passes with no unapproved write left open, and every inventory row leaves `before-the-log` within one rotation cycle.
