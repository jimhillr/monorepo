---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Mint and approve in pane / Phase 1: change log and inventory"
order: 20
added: 2026-12-12
---

Phase 1 of [secrets decision 0004](../docs/decisions/0004-mint-and-approve-in-pane.md) ([plan section 9](../docs/plans/2026-12-mint-and-approvals-in-pane.md#9-the-change-log)). Absorbs [service-audit-log-and-alerts](../docs/issues/service-audit-log-and-alerts.md).

1. Add the change log to secret management's SQLite Durable Object: entries `requested`, `approved`, `declined`, `expired`, `written`, `revoked`, `failed`, `unapproved-write`, `break-glass`, `recorded`, with names, targets, scopes before and after, requester, approver, hashes and an HMAC-SHA-384 fingerprint, never a value. Hash-chain entries with SHA-384 and sign each day's head with ML-DSA-65 (RustCrypto `ml-dsa`, check its license in `chores licenses`). Add a `chores` verifier for the chain.
2. Infra Mint and secret management's own mints write entries (Infra Mint calls secret management with GitHub OIDC).
3. Build the inventory ([plan section 9.1](../docs/plans/2026-12-mint-and-approvals-in-pane.md#91-the-inventory-of-every-secret-jim-2026-12-12)): join every `docs/secrets.toml`, the vault files, the live audit's names and last-updated times ([declared-secrets phase 2](declared-secrets-2-live-audit.md)) and the log, one row per secret per target with last rotation, approver and status. Every existing secret starts as `before-the-log`.
4. Export the log and `inventory.json` daily to a `secrets-log` data branch on both forges from a Worker cron in secret management's `wrangler.toml`, with a scheduled-task doc so `chores schedules` lists it.
5. pane's Changes and Inventory pages, read-only, behind Access.
6. Alerts to Jim on an unapproved write, a refused `credential` or `root` request, an unknown caller or a chain that fails to verify.

Done when every mint since this landed is in the log, the chain verifies, and the Inventory page lists every live secret.
