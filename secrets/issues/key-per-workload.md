---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / One key per workload"
order: 10
added: 2026-12-22
---

Bring existing keys in line with [secrets decision 0006](../docs/decisions/0006-one-key-per-workload-named-after-it.md) (Jim, 2026-12-22: one key per workload, named at the vendor after that workload's resource ID). First list, in this file's PR, every key in [secret-rotation.md](../../standards/docs/secret-rotation.md) and every `vendor_name` in [infra/docs/secrets.toml](../../infra/docs/secrets.toml) that is shared by more than one workload (for example the repository-wide `CLOUDFLARE_INFRA_READ_TOKEN`, read by every PR plan) or named something other than its workload, and check each vendor's free-plan key limit before planning a split. Then: add a check to `infra`'s declared-credential tests that fails when two declarations for the same vendor share a `vendor_name`, or when a credential bound to a workload with a resource ID doesn't use it; give each row in secret-rotation.md its vendor-side name; and rename or split each listed key at its next rotation (Infra Mint for minted ones, the runbook's rotate step for the rest), never by an out-of-cycle write. Credential-adjacent: Jim approves.
