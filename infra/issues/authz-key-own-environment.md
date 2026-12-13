---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Grants in the repo / Phase 3c: keys in each product's own environment"
order: 36
added: 2026-12-12
---

When sparkhill deploys from its own `deploy-sparkhill` environment ([iam decision 0002](../../iam/docs/decisions/0002-deploy-token-per-project.md), once it lands and its token is active), move `SPARKHILL_AUTHZ_OPEN_KEY` there: set its `targets` to `["deploy-sparkhill"]` in [infra/docs/secrets.toml](../docs/secrets.toml) (Infra Mint copies it and prunes the `production` copy; the value must move, not be remade, or every grant needs resealing), store it as `AUTHZ_OPEN_KEY`, and replace the sparkhill-only `startsWith` line in [.github/workflows/mise-projects.yml](../../.github/workflows/mise-projects.yml) with a plain `secrets.AUTHZ_OPEN_KEY`, so every product's key reaches only its own deploys with no product named in the shared workflow. Credential change: Jim approves.
