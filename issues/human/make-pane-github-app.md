---
id: HUM-058Y
added: 2026-12-12
unblocks: pane/issues/priorities-page-edit.md
blocked: "pane's /api/priorities route (pane/issues/priorities-page-edit.md) is deployed"
runbook: standards/docs/runbooks/make-pane-github-app.md
---

## Requirement

Create the GitHub App jimhillr-pane-app on the jimhillr account (Contents and Pull requests write on jimhillr/monorepo only, no webhook), install it, and put its App ID and private key into the jimhillr-pane Worker's secrets. It lets pane's Priorities page open the pull request for a priorities change itself (Jim chose this on 2026-12-12), and later pane's other repo writes (forge decision 0010).

## Why it can't be automated

Only the owner of a GitHub account can create a GitHub App and its private key; GitHub has no API for it. The key is a new credential, so it is Jim's under the credential rule (secrets/AGENTS.md).

## Runbook

[Make the pane GitHub App](../../standards/docs/runbooks/make-pane-github-app.md)
