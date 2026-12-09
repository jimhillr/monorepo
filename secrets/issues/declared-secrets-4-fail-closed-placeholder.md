---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Declared secrets / Phase 4: placeholders fail closed and runbooks say edit"
order: 40
added: 2026-12-08
---

Phase 4 of [secrets decision 0003](../docs/decisions/0003-declared-secrets-named-by-kind.md). In the shared Worker code, treat any value starting `jimhillr-unset-` as missing: routes that need it answer `503` and `/readyz` names the unset secret. Change every runbook that makes a key (start with [make-stripe-restricted-keys.md](../../standards/docs/runbooks/make-stripe-restricted-keys.md)) from "Add, type Secret" to "edit the existing secret", keeping create and paste in one sitting. Done when no runbook in `standards/docs/runbooks/` or any project's `docs/runbooks/` tells a person to add a secret or variable.
