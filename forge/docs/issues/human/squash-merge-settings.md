---
kind: todo
priority: backlog
added: 2026-11-28
runbook: forge/docs/user/README.md
---

# Squash-only merge settings on every GitLab project

- Owner: Jim
- Status: open, asked 2026-11-28
- Verify: `forge conformance --host gitlab-monorepo --push-only` and `--host gitlab-sandbox` both pass case 12.

## Requirement

On `jim.hill.r/monorepo` and `jim.hill.r/forge-sandbox`, open Settings > Merge requests and set: Merge method = "Fast-forward merge"; Squash commits when merging = "Require"; Squash commit message template = `%{title} (%{local_reference})`, on one line with nothing else. Save. Every MR then lands as one commit titled `Title (!123)` with an empty body, the same as GitHub's `Title (#123)` (decision 0001, point 7). With fast-forward, an MR that's behind main shows "Rebase" first. That's expected, and the gate's merge trains do it themselves later.

## Why it can't be automated

These are Maintainer settings, and the agent tokens are Developer on purpose.

## Runbook

[forge/docs/user/README.md#conformance](../../user/README.md#conformance)
