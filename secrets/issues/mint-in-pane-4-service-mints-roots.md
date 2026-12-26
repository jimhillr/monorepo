---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Mint and approve in pane / Phase 4: secrets mints, roots in Secrets Store"
order: 50
added: 2026-12-12
blocked_by: [secrets/issues/mint-in-pane-3-every-write-through-pane.md]
---

Phase 4 of [secrets decision 0004](../docs/decisions/0004-mint-and-approve-in-pane.md) ([plan sections 6.3 and 8](../docs/plans/2026-12-mint-and-approvals-in-pane.md#63-roots)). Absorbs [service-roots-not-in-secrets-store](../docs/issues/service-roots-not-in-secrets-store.md) and the infra half of [secrets phase 3](../docs/issues/secrets-phase-3-write-and-credential-levels.md).

1. Check Secrets Store's current limits and pricing, then put the roots there, bound only to secret management, each written through pane.
2. Secret management runs `infra mint`'s logic itself after approval and writes to targets; Infra Apply's credential runs get 15-minute plan-bound tokens from it.
3. Delete the Infra Mint workflow, `infra mint` (`infra/src/mint/`) and `infra/docs/secrets.toml`'s minting fields, retire the `infra-credentials` environment (with Jim's approval, `needs-human`), and update decisions 0010 and 0011, `secrets/AGENTS.md`, the stance and `standards/docs/secret-rotation.md`.

Done when no root is in any GitHub secret and Infra Mint is gone.
