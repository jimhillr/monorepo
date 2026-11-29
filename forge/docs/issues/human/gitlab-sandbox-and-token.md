---
kind: todo
priority: backlog
added: 2026-11-28
runbook: forge/docs/user/README.md
---

# GitLab sandbox project and token

- Owner: Jim
- Status: done 2026-11-28. Project `jim.hill.r/forge-sandbox` (private). Its project access token `forge-sandbox-agent` has the Developer role, `api` and `write_repository` scopes, and expires 2026-12-28.
- Jim-only settings: branch protection, project visibility and members. A Developer token can't change these, so Jim sets them as owner. They're currently main protected, Maintainers-only push and merge, no force push.
- Follow-up: moving to a dedicated environment and secret store, plus renewal before 2026-12-28, is tracked in [dedicated-cloud-environment-and-secret-store.md](dedicated-cloud-environment-and-secret-store.md).

## Requirement

The token lives as the environment variable `GITLAB_FORGE_SANDBOX_TOKEN` in the default cloud environment ([Project settings](#project-settings/environment), then Cloud environment, then the gear, then Environment variables). The mobile app has no separate "Network secrets" section, so use environment variables.

## Why it can't be automated

GitLab accounts and tokens need a person, and agents never handle token values.

## Runbook

[forge user guide](../../user/README.md)
