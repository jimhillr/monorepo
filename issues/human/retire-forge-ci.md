---
added: 2026-12-08
unblocks: GitLab CI running from the repo when it is turned back on, and removing the last forge-ci resource
runbook: standards/docs/runbooks/retire-forge-ci.md
---

## Requirement

After the PR for forge decision 0012 lands: in jim.hill.r/monorepo clear Settings > CI/CD > General pipelines > CI/CD configuration file so GitLab uses the repo's own .gitlab-ci.yml, delete the GATE_READ_TOKEN CI variable and revoke the forge-gate-read access token, then delete the GitLab project jim.hill.r/forge-ci. GitLab CI is off today, so nothing breaks in between, but GitLab MR pipelines can't run again until the setting is cleared.

## Why it can't be automated

Changing project CI settings, revoking tokens and deleting a project need the Owner role on jim.hill.r. Agent and service account tokens are Developer or Maintainer on purpose, and IaC never deletes (decision 0007).

## Runbook

[Delete the forge-ci GitLab project](../../standards/docs/runbooks/retire-forge-ci.md)
