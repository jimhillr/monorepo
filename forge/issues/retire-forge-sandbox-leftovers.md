---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

Finish retiring forge-sandbox in the repo. The staged patches 0011 and 0014 in `/mnt/project-files/forge/patches/` never landed and no longer apply to main: the `gitlab-sandbox` host is gone from [forge/hosts.toml](../hosts.toml) (forge decision 0012's PR); still update the sandbox mentions in [cloud-environment-tokens.md](../docs/runbooks/cloud-environment-tokens.md), [decision 0001](../docs/decisions/0001-provider-agnostic-processes.md) and the local gate Worker's dev setup ([forge/gate/mise.toml](../gate/mise.toml) and its CONTRIBUTING.md still read `GITLAB_FORGE_SANDBOX_TOKEN`). Delete the done human tasks [squash-merge-settings.md](../docs/issues/human/squash-merge-settings.md) and [gitlab-monorepo-import.md](../docs/issues/human/gitlab-monorepo-import.md) after checking each is done. The sandbox token is revoked and the project's deletion is the human task [delete-forge-sandbox.md](../../issues/human/delete-forge-sandbox.md). Run `forge conformance --host gitlab-monorepo --push-only` after; cases 1, 2 and 12 must still pass.
