---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Grants in the repo / Phase 3: mint a key per product"
order: 30
added: 2026-12-07
---

Teach Infra Mint (infra/scripts/mint.sh) to make a per-product authz key pair: private half only as AUTHZ_OPEN_KEY in the product's deploy environment, public half committed at <project>/authz/recipient.pub by PR; plus a rotate mode that reseals every grant and opens a PR, and a row in standards/docs/secret-rotation.md (yearly). Credential change: Jim approves. Design: [auth_sdk decision 0001](../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md) item 5.
