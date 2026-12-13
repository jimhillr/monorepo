---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Grants in the repo / Phase 3b: rotate a product's key"
order: 35
added: 2026-12-12
---

Teach Infra Mint to rotate a product's authz key ([runbook](../../standards/docs/runbooks/authz-keys.md)): in one run, open every grant in `<project>/authz/grants/` with the old `<PROJECT>_AUTHZ_OPEN_KEY`, make a new key pair, reseal each grant with the new recipient, store the new key, and open a PR with the new `recipient.pub` and resealed grants; the old key is then gone, so grants deleted earlier can't be opened from git history (crypto-shredding, [auth_sdk decision 0001](../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md) item 5). Then let an `authz-key` credential be `rotation = "yearly"` (or raise its generation) instead of `never` in [infra/src/declared.rs](../src/declared.rs), and update the `SPARKHILL_AUTHZ_OPEN_KEY` row in [secret-rotation.md](../../standards/docs/secret-rotation.md). Credential change: Jim approves.
