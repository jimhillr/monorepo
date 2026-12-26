---
kind: fix
priority: priority
tags: [agent-generated]
epic: iam / Per-project deploy tokens
order: 20
added: 2026-12-12
blocked_by: [iam/issues/deploy-token-activate.md, operate/issues/jobs-free-tier-usage.md, operate/issues/jobs-public-surfaces.md, operate/issues/jobs-security-scans.md, operate/issues/jobs-retire-resources.md, operate/issues/jobs-feedback-export.md]
---

After [deploy-token-activate](deploy-token-activate.md): retire the shared `jimhillr-deploy` token ([iam decision 0002](../docs/decisions/0002-deploy-token-per-project.md) point 6). Give each job that still reads `production`'s or `infra`'s `CLOUDFLARE_API_TOKEN` its own declared token with only what it reads: tofu-state-deploy.yml (Workers Editor on jimhillr-tofu-state, D1 Edit), all-free-tier-usage.yml, all-public-surfaces.yml, all-security-scans.yml, all-retire-resources.yml, telemetry-feedback-export.yml (Account Analytics Read) and Infra Mint's state-origin lookup. Then remove `cloudflare-deploy` from infra/docs/secrets.toml, make `chores deploy-envs` answer no environment (no token) for a project without its own instead of `production`, and delete the old token and its `production` copy by hand (IaC never deletes). $0.

Wait for the five `jobs-*` moves: each job gets its own token on the job engine and its workflow is deleted, so only tofu-state-deploy.yml and Infra Mint still need one here.
