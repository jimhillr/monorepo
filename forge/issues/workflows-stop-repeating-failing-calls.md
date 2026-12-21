---
kind: fix
priority: priority
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 40
added: 2026-12-20
---

Three workflow habits break GitHub's "Do not ignore errors" and "Pause between mutative requests" rules ([GitHub's documented limits](../docs/research/2026-12-github-limits.md), [callers audit](../docs/research/2026-12-github-callers.md) gap 7):

1. [`pull-request-ci.yml`](../../.github/workflows/pull-request-ci.yml) creates the `security`, `cost` and `needs-human` labels on every run and discards the 422 each time; [`infra-plan.yml`](../../.github/workflows/infra-plan.yml) does it with `gh label create`. GitHub: "ignoring repeated validation errors may result in the suspension of your app for abuse". Make the labels once in the `infra` github stack and delete the create calls.
2. [`all-prune-actions-storage.yml`](../../.github/workflows/all-prune-actions-storage.yml) and [`all-delete-branches.yml`](../../.github/workflows/all-delete-branches.yml) send one `DELETE` after another with no pause and carry on after a failure. Move each loop into a `chores` command that goes through the forge client (its write budget, a second between writes, a full stop on a limit answer). The prune half is [prune-actions-storage-in-chores](prune-actions-storage-in-chores.md).
3. `all-delete-branches.yml` asks for each branch's ref before deleting it; a 404 on the delete says the same thing in one call.

Rule 8 of [forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md). Workflow files are Jim-only paths, so this needs his approval.

Cost now, at 5x and at 100x: none.
