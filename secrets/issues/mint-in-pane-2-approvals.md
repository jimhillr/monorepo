---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Mint and approve in pane / Phase 2: approve in pane"
order: 30
added: 2026-12-12
blocked_by: [secrets/issues/mint-in-pane-1-change-log.md]
---

Phase 2 of [secrets decision 0004](../docs/decisions/0004-mint-and-approve-in-pane.md) ([plan sections 5 and 8](../docs/plans/2026-12-mint-and-approvals-in-pane.md#5-what-jim-sees-before-he-approves)). The pane UI is [pane's passkey page issue](../../pane/issues/secrets-passkey-approval-page.md); this is secret management side.

1. Secret management turns each merged declaration change, and each credential apply's saved plan and guard report, into one change request with the card in plan section 5, computed by secret management: plain-words line, scope diff with a permission explanation table, targets, level, expiry, plan changes by review domain, cost and end-user risk flags, what declining means, hashes.
2. Passkey (WebAuthn) approval records: request hash, single-use nonce, 30-minute expiry, verified by secret management against Jim's registered public key. Add WebAuthn to the cryptography inventory as a classical exception.
3. `infra/scripts/env-gate.sh` (Infra Mint, Infra Apply's credential job) accepts secret management's approval record; drop the GitHub environment reviewer once it does. The apply job polls at most 10 minutes, and the gate re-dispatches it after approval.
4. A human task with runbook for Jim to register his passkey and a second one on another device.
5. Weekly batch card for rotations with unchanged scopes.

Done when two weeks of mints and credential applies are approved only in pane.
