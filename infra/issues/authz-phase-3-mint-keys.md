---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Grants in the repo / Phase 3: mint a key per product"
order: 30
added: 2026-12-07
---

Teach Infra Mint (infra mint (infra/src/mint/, declared in infra/docs/secrets.toml)) to make a per-product authz key pair: private half only as AUTHZ_OPEN_KEY in the product's deploy environment, public half committed at <project>/authz/recipient.pub by PR; plus a rotate mode that reseals every grant and opens a PR, and a row in standards/docs/secret-rotation.md (yearly). The key pair comes from `auth_sdk_authz::seal::OpeningKey::generate` (phase 2), so mint it with a small Rust step (such as a `chores authz keygen` that writes the private half only to the secret, never to stdout or a log) rather than in shell; `chores authz open` already reads `AUTHZ_OPEN_KEY`. Credential change: Jim approves. Design: [auth_sdk decision 0001](../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md) item 5.
