---
kind: todo
priority: priority
added: 2026-11-28
runbook: forge/docs/runbooks/cloud-environment-tokens.md
---

# Rotate the GitLab monorepo agent token, which leaked into a session log

- Owner: Jim
- Priority: high, do it today

## Requirement

- The project access token `monorepo-agent` (`GITLAB_MONOREPO_TOKEN`, role Developer, scopes `api` and `write_repository`) was printed by a git message into an agent session's log on 2026-11-28. Treat it as leaked.
- In GitLab, open `jim.hill.r/monorepo`, then Settings, then Access tokens. Create a new project token `monorepo-agent`, role Developer, scopes `api` and `write_repository`, expiring in 30 days (the old one was set to 2027-03-31, longer than the 30 days planned).
- Put the new value in the cloud environment as `GITLAB_MONOREPO_TOKEN`, replacing the old one ([cloud environment tokens](../../runbooks/cloud-environment-tokens.md), steps 1 to 4).
- Revoke the old `monorepo-agent` token on the same GitLab page. Sessions already running keep the old value and stop working on GitLab until they restart, which is expected.
- Check the project's activity (Manage, then Activity) for pushes, MRs or setting changes since 2026-11-28 that no agent thread or you made.
- Ask any thread to run the forge token check, which never prints values.

## Why it can't be automated

Agents must never see, enter or make token values, and only the account owner can make project tokens or change cloud environment settings. The secrets domain's secret management (secrets plan section 4.8) is designed to remove this task: agent sessions would get short-lived tokens instead of a long-lived one pasted into an environment variable.

## Runbook

[cloud environment tokens](../../runbooks/cloud-environment-tokens.md)

- Prevention, for agents: never put a token in a git remote URL. Git can print the URL in errors and push output. Use a credential helper that reads the env var, for example `git config credential.helper '!f(){ echo username=oauth2; echo "password=$GITLAB_MONOREPO_TOKEN"; }; f'`, and a plain `https://gitlab.com/...` remote.
