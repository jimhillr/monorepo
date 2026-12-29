---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 22
added: 2026-12-19
---

Move what is left of `all-retire-resources.yml` off GitHub ([plan](../docs/plans/2026-12-off-github-actions.md)), then delete the workflow. Old Pages deployments moved to the [job engine](../job_engine/README.md) on 2026-12-29, with the **Temporary resources** light on pane. Two parts still run on GitHub, under the **Retired resources** light:

1. **Approved deletions:** the `[[retired]]` entries in [standards/resources.toml](../../standards/resources.toml) past their `delete_after` (Pages projects, Containers applications, Workers with their custom domains). The rules are `chores/src/retire_approved.rs`, with everything in [Safe deletion order](../../standards/docs/resources.md#safe-deletion-order). To move: put the rules in a library both can use; build the entries, the claims (`resources.sh claims`) and the open human tasks into the engine, as `build.rs` does for the public surfaces; and add Workers Scripts Write and Containers Write to a token. **Ask Jim first:** Cloudflare can't limit those to one Worker, so that token could delete any of them. Today only the deploy token can.
2. **Branches 7 days after their pull request closed**, through `all-delete-branches.yml`. The engine holds no forge write key and should not get one. The relay in secret management already deletes a `claude/*` branch on both forges, so this fits there or in the gate ([gitlab-copies-cleanup](../../forge/issues/gitlab-copies-cleanup.md)).

**No Run now** for either: they delete for good, so [pane decision 0006](../../pane/docs/decisions/0006-start-checks-from-pane.md) keeps them off the button. A button that only lists what is due would be safe; adding one amends that decision, so ask Jim in that PR.
