---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

Finish retiring forge-sandbox in the repo. The staged patches 0011 and 0014 in `/mnt/project-files/forge/patches/` never landed and no longer apply to main: drop the `gitlab-sandbox` host from [forge/hosts.toml](../hosts.toml) (and the sandbox notes in `forge/src/hosts.rs`), and update the sandbox mentions in [cloud-environment-tokens.md](../docs/runbooks/cloud-environment-tokens.md), the [user guide](../docs/user/README.md) and [decision 0001](../docs/decisions/0001-provider-agnostic-processes.md). Delete the done human tasks [squash-merge-settings.md](../docs/issues/human/squash-merge-settings.md) and [gitlab-monorepo-import.md](../docs/issues/human/gitlab-monorepo-import.md) after checking each is done. The sandbox token is revoked and the project's deletion is the human task [delete-forge-sandbox.md](../../issues/human/delete-forge-sandbox.md). Run `forge conformance --host gitlab-monorepo --push-only` after; cases 1, 2 and 12 must still pass.
