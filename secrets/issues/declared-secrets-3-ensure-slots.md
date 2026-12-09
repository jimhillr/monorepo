---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Declared secrets / Phase 3: IaC makes the slot"
order: 30
added: 2026-12-08
---

Phase 3 of [secrets decision 0003](../docs/decisions/0003-declared-secrets-named-by-kind.md). A create-only `chores secrets ensure` step, run before every deploy (Workers) and in the Infra workflow (GitHub, inside `infra-credentials`), that creates each declared secret missing from its target as a secret with the value `jimhillr-unset-<NAME>`. It never reads, overwrites or deletes a value, and it uses no OpenTofu state. First check whether `wrangler` config can declare required secrets itself and use that if so. Done when deploying a Worker with a new declared secret leaves a secret-typed placeholder on it and a second deploy changes nothing.
