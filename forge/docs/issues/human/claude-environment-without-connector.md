---
kind: todo
priority: backlog
added: 2026-11-29
runbook: forge/docs/runbooks/claude-environment-without-connector.md
---

# Run agent sessions without the built-in GitHub connection

- Owner: Jim
- Needs first: the GitHub Apps task, and a thread confirming `chores creds` clones and pushes
- Unblocks: forge decision 0005 phase 5

## Requirement

Put one `JIMHILLR_AGENT_KEY` and the setup script in the cloud environment, remove `GITLAB_MONOREPO_TOKEN`, then remove `jimhillr/monorepo` from the Claude project and Claude's GitHub App from the repo ([decision 0005](../../decisions/0005-machine-identities.md) point 4).

## Why it can't be automated

Only Jim can change the Claude project's settings, its cloud environment and the Apps installed on his GitHub account.

## Runbook

[claude-environment-without-connector.md](../../runbooks/claude-environment-without-connector.md)
