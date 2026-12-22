---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Keys that seal things / Phase 2: move a key without replacing it"
order: 20
added: 2026-12-22
---

A key that seals something changes place only by copying its value ([secrets decision 0005](../docs/decisions/0005-own-keys-only-where-needed.md) item 5): a workflow whose second job (new environment) makes a one-run X-Wing key pair and passes only its recipient to the first job (old environment), which seals the live key to it; the second job opens it, stores it in the new target and checks the derived recipient matches the committed one; then Infra Mint prunes the old copy. Unblocks [infra/issues/authz-key-own-environment.md](../../infra/issues/authz-key-own-environment.md). Credential change: Jim approves.
