---
added: 2026-11-29
unblocks: Deploys from GitLab main merges
runbook: standards/docs/runbooks/gitlab-to-github-deploy-mirror.md
---

## Requirement

Add a GitLab push mirror of main to github.com/jimhillr/monorepo over SSH, add its public key to GitHub as a write deploy key, and let deploy keys bypass the Default ruleset. Every GitLab main merge then reaches GitHub main, and GitHub's existing Push Main CI/CD deploys it with the secrets it already has. This unblocks deploys of every product merged on GitLab (cookbook, Blue Eel, bear_down, sparkhill, cahokia, pane) until the deploy service (deploy decision 0001, phase 2) replaces it.

## Why it can't be automated

Only a GitLab Maintainer can add a mirror (the agent token is a Developer), and only a GitHub admin can add a deploy key and change a ruleset's bypass list. jimhillr-agt is suspended on GitHub, and agents never hold ruleset or admin rights (decision 0010).

## Runbook

[Mirror GitLab main to GitHub so merges deploy](../../standards/docs/runbooks/gitlab-to-github-deploy-mirror.md)
