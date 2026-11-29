---
kind: todo
priority: backlog
added: 2026-11-29
runbook: forge/docs/runbooks/github-apps.md
---

# Make the jimhillr-agt, jimhillr-reviewer and jimhillr-gate GitHub Apps

- Owner: Jim
- Needs first: each App's holder Worker deployed (a thread says which are ready)
- Unblocks: forge decision 0005 phase 4, agent writes to GitHub without a user account
- Replaces: the `jimhillr-automation` App task

## Requirement

Create three private GitHub Apps on the `jimhillr` account from the links a thread posts, install each on `jimhillr/monorepo` only, and put each private key in its holder Worker's secret. Permissions are in [plan section 2.1](../../plans/2026-11-machine-identities.md#21-github-three-apps).

## Why it can't be automated

Only the account owner can create and install a GitHub App, and agents never hold an App's private key.

## Runbook

[github-apps.md](../../runbooks/github-apps.md)
