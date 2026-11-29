---
kind: todo
priority: backlog
added: 2026-11-28
runbook: forge/docs/runbooks/cloud-environment-tokens.md
---

# Move forge tokens to a dedicated cloud environment and secret store

- Owner: Jim

## Requirement

- Create a dedicated `jimhillr` cloud environment for this project, instead of the default one.
- Move `GITLAB_FORGE_SANDBOX_TOKEN`, and every later git-host token (GitLab mirror, third-host agent, R2 backup), out of plain environment variables. Put them in the environment's secret store where one is offered (for example a "Network secrets" or "API credentials" section, which the mobile app didn't show on 2026-11-28).
- Delete the copy from the default environment afterwards.
- Renew the sandbox token before it expires on 2026-12-28.

## Why it can't be automated

Agents must never see or enter token values, and cloud environment settings are changed by the account owner in Claude's settings.

## Runbook

[cloud environment tokens](../../runbooks/cloud-environment-tokens.md)
