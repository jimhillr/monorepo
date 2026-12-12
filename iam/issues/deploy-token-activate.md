---
kind: fix
priority: priority
tags: [agent-generated]
epic: iam / Per-project deploy tokens
order: 10
added: 2026-12-12
---

Waits for [HUM-Z3G2](../../issues/human/make-project-deploy-tokens.md). Once Jim says the Infra Mint run made the project deploy tokens, read that run's summary and open one PR that sets `active = true` in [infra/docs/secrets.toml](../../infra/docs/secrets.toml) for each project whose `deploy-<project>` environment now holds `CLOUDFLARE_API_TOKEN`, so its deploys move off the shared token ([iam decision 0002](../docs/decisions/0002-deploy-token-per-project.md) point 6). A credential change: Jim approves it. Verify with the next Push Main CI/CD: each deployed project's job runs in its own environment and its live version.json check passes. $0.
