---
id: HUM-Z61T
added: 2026-12-01
unblocks: retiring the last forge-sandbox resource
runbook: standards/docs/runbooks/delete-forge-sandbox.md
---

## Requirement

Delete the GitLab project jim.hill.r/forge-sandbox. It was the throwaway host for the forge conformance suite; that suite has passed there, its token is revoked and it is retired from forge/hosts.toml, so the project only lingers as an unused resource.

## Why it can't be automated

Deleting a GitLab project needs the Owner role. Agent and service account tokens are Developer or Maintainer, and the sandbox's own token is revoked, so no agent or workflow can delete it.

## Runbook

[Delete the forge-sandbox GitLab project](../../standards/docs/runbooks/delete-forge-sandbox.md)
