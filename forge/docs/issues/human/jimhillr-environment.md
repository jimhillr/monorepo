---
kind: todo
priority: priority
added: 2026-11-29
runbook: forge/docs/runbooks/jimhillr-environment.md
---

# Move agent sessions to the jimhillr environment with a network secret

- Owner: Jim
- Needs first: `GITLAB_AGT_TOKEN` set on secret management ([gitlab-service-accounts.md](../../runbooks/gitlab-service-accounts.md))
- Unblocks: no secrets in session environment variables, and revoking the leaked `monorepo-agent` token

## Requirement

Select the `jimhillr` cloud environment for the project and add the agent key there as a network secret for the secret management host, header `X-Jimhillr-Agent-Key` (Jim, 2026-11-29: "this rotating should also handle the migration to network secrets and the new Claude env").

## Why it can't be automated

Only Jim can enter a secret value and choose the project's environment; agents never see or make token values (decision 0010).

## Runbook

[jimhillr-environment.md](../../runbooks/jimhillr-environment.md)
