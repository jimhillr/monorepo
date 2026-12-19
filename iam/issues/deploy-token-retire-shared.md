---
kind: fix
priority: priority
tags: [agent-generated]
epic: iam / Per-project deploy tokens
order: 20
added: 2026-12-12
---

After [deploy-token-activate](deploy-token-activate.md): retire the shared `jimhillr-deploy` token ([iam decision 0002](../docs/decisions/0002-deploy-token-per-project.md) point 6). Give each job that still reads `production`'s or `infra`'s `CLOUDFLARE_API_TOKEN` its own declared token with only what it reads: tofu-state-deploy.yml (Workers Editor on jimhillr-tofu-state, D1 Edit), all-free-tier-usage.yml, all-public-surfaces.yml, all-security-scans.yml, all-retire-resources.yml, telemetry-feedback-export.yml (Account Analytics Read) and Infra Mint's state-origin lookup. Then remove `cloudflare-deploy` from infra/docs/secrets.toml, make `chores deploy-envs` answer no environment (no token) for a project without its own instead of `production`, and delete the old token and its `production` copy by hand (IaC never deletes). $0.
