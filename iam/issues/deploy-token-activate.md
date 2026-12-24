---
kind: fix
priority: priority
tags: [agent-generated]
epic: iam / Per-project deploy tokens
order: 10
added: 2026-12-12
---

Jim's part is done ([runbook](../../standards/docs/runbooks/make-project-deploy-tokens.md), HUM-Z3G2): [Infra Mint](https://github.com/jimhillr/monorepo/actions/runs/49462973595) made the five Pages-only tokens on 2026-12-15. Read that run's summary and open one PR that sets `active = true` in [infra/docs/secrets.toml](../../infra/docs/secrets.toml) for each project whose `deploy-<project>` environment now holds `CLOUDFLARE_API_TOKEN`, so its deploys move off the shared token ([iam decision 0002](../docs/decisions/0002-deploy-token-per-project.md) point 6). In the same PR, move each other `production` secret that project's deploy reads into its `deploy-<project>` environment (today `SPARKHILL_AUTHZ_OPEN_KEY` and `BEAR_DOWN_TURNSTILE_SECRET_KEY`: set their `targets` to the project's environment), or its deploy loses them. A credential change: Jim approves it. Verify with the next Push Main CI/CD: each deployed project's job runs in its own environment and its live version.json check passes. $0.

Blocked in part (2026-12-15): Cloudflare's token API offers no per-Worker scope yet, so Infra Mint skips the tokens of projects that deploy Workers (bear_down, cookbook, forge, pane, secrets, sparkhill, sponsor, telemetry) and makes only the Pages-only ones (cahokia, controlled_chaos, design_system, jimhillr, me). Activate those five now; the rest wait until a group in `GET /accounts/{id}/tokens/permission_groups` lists a Worker scope (the mint's skip line goes away by itself then), or until Jim chooses account-wide Workers Editor for them ([iam decision 0002](../docs/decisions/0002-deploy-token-per-project.md) Downsides).
