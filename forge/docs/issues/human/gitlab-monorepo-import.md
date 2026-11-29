---
kind: todo
priority: priority
added: 2026-11-28
runbook: forge/docs/user/README.md
---

# Import the monorepo into GitLab (unblock level 1)

- Owner: Jim
- Status: open, asked 2026-11-28
- Verify: `forge conformance --host gitlab-monorepo --push-only` passes cases 1 and 2. It tries a push and a force push to main, which must be refused, opens no MRs, and skips any push the settings say would land.

## Requirement

(1) on GitLab, New project > Import project > Repository by URL, `https://github.com/jimhillr/monorepo.git`, into `jim.hill.r` as `monorepo`, visibility Private. (2) Check Settings > Repository > Protected branches: `main` is protected, Maintainers allowed to push and merge, force push off. (3) Keep yourself as the only member. (4) Settings > CI/CD > Variables: Minimum role to use pipeline variables = Maintainer. (5) Settings > Access tokens: a project token `monorepo-agent`, role Developer, scopes `api` and `write_repository`, expiry 30 days. Add it as the environment variable `GITLAB_MONOREPO_TOKEN` in the default cloud environment, the same way as `GITLAB_FORGE_SANDBOX_TOKEN`. Unblocks GitLab level 1: merging docs, plans and issue files on GitLab while GitHub is suspended.


## Why it can't be automated

agents never create accounts, projects or tokens, and the agent token is Developer on purpose.


## Runbook

[forge/docs/user/README.md#conformance](../../user/README.md#conformance)
