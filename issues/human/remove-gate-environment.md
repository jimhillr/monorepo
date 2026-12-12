---
id: HUM-4TSB
added: 2026-12-12
unblocks: No idle credential that can push GitLab's main
runbook: standards/docs/runbooks/remove-gate-environment.md
---

## Requirement

Delete the GitHub environment gate on jimhillr/monorepo (it holds GITLAB_GATE_PUSH_TOKEN), then revoke the gate-land token of the GitLab service account jimhillr-gate. Nothing uses them since the Gate Land workflow was removed (forge decision 0007 amendment, PR 1489): the merger Worker lands every change with its own credentials.

## Why it can't be automated

Only the repository owner can delete a GitHub environment and only a GitLab Owner can revoke a service account token, and agents never change credentials (decision 0010).

## Runbook

[Remove the gate environment and its GitLab push token](../../standards/docs/runbooks/remove-gate-environment.md)
