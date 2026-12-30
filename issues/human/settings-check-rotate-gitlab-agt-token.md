---
id: HUM-2K6R
added: 2026-12-29
unblocks: "an up-to-date check of rotate-gitlab-agt-token in standards/settings.toml"
runbook: standards/docs/runbooks/settings-check.md
---

## Requirement

Check rotate-gitlab-agt-token: jimhillr-agt has exactly one active token, made within the last 30 days with scopes api and write_repository, and secret management holds it as GITLAB_AGT_TOKEN (forge/docs/runbooks/gitlab-service-accounts.md) (GitLab: jim.hill.r/monorepo > Settings > Service accounts > jimhillr-agt > Manage access tokens, and secret management Worker secret GITLAB_AGT_TOKEN (jimhillr-secrets)). Reply ok or what is wrong. (Periodic, every 30d. Never checked. Covers SECR-013.)

## Why it can't be automated

This setting is made by hand in GitLab (jim.hill.r/monorepo > Settings > Service accounts > jimhillr-agt > Manage access tokens, and secret management Worker secret GITLAB_AGT_TOKEN (jimhillr-secrets)), and no file in the repo or API an agent can reach holds it, so only a person can look at it.

## Runbook

[Answer a settings check](../../standards/docs/runbooks/settings-check.md)
