---
kind: todo
priority: priority
added: 2026-11-29
runbook: forge/docs/runbooks/gitlab-service-accounts.md
---

# Make the jimhillr-agt and jimhillr-gate service accounts on GitLab

- Owner: Jim
- Needs first: MR !50 merged
- Unblocks: forge decision 0005 phase 1, and retires the leaked `monorepo-agent` token

## Requirement

In `jim.hill.r/monorepo`, make two project service accounts, `jimhillr-agt` (Developer) and `jimhillr-gate` (Maintainer), each with one token. The agt token replaces `GITLAB_MONOREPO_TOKEN` in the cloud environment, the gate token replaces `MERGE_TOKEN` on the merger Worker, and `monorepo-agent` is revoked ([decision 0005](../../decisions/0005-machine-identities.md)).

## Why it can't be automated

Only the project's Owner can make service accounts and tokens, and agents never see or make token values.

## Runbook

[gitlab-service-accounts.md](../../runbooks/gitlab-service-accounts.md)
