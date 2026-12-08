---
id: HUM-R5TN
added: 2026-12-05
unblocks: The merge gate as the only writer of GitHub main
runbook: standards/docs/runbooks/gitlab-to-github-deploy-mirror.md
---

## Requirement

Delete the `gitlab-mirror` deploy key at https://github.com/jimhillr/monorepo/settings/keys, and remove **Deploy keys** from the Default ruleset's bypass list at https://github.com/jimhillr/monorepo/settings/rules. Jim deleted the GitLab push mirror itself on 2026-12-05, after it force-pushed GitLab's older main over GitHub's and stopped the merge gate. The key still has write access to main and a way past the ruleset, so it must go too.

## Why it can't be automated

Only a GitHub admin can delete a deploy key or change a ruleset's bypass list. Agents never get admin or ruleset rights, and ruleset bypass lists are Jim's alone (decision 0010).

## Runbook

[Mirror GitLab main to GitHub so merges deploy](../../standards/docs/runbooks/gitlab-to-github-deploy-mirror.md), "Undo or rotate", **Remove access**.
