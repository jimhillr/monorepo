---
kind: todo
priority: priority
added: 2026-11-29
runbook: forge/docs/runbooks/gate-land.md
---

# Give the gate job its GitLab push token

- Owner: Jim
- Needs first: the `jimhillr-gate` GitLab service account
- Unblocks: two forges with no primary, phase 4 (the gate lands on both forges)

## Requirement

Make a `gate-land` token on the GitLab `jimhillr-gate` service account (write_repository), let `jimhillr-gate` push GitLab's main, and put the token in a new GitHub environment `gate`, limited to main, as `GITLAB_GATE_PUSH_TOKEN` (Jim, 2026-11-29, chose to have the gate build the commit).

## Why it can't be automated

Only the GitLab project's Owner can make service account tokens and change branch protection, and agents never see or make token values (decision 0010).

## Runbook

[gate-land.md](../../runbooks/gate-land.md)
