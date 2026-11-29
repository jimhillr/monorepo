# deploy user guide

## Who it's for

Jim and any human collaborator.

## Getting started

There is nothing to install. Deploy runs on its own after a change merges; you see it on pane's health page. The [README](../../README.md) links the mission, roadmap and decisions.

## How to

### What happens after you approve

You approve a change on its forge. The gate merges it and tells deploy. Deploy builds each affected service, puts it live in order, and runs its smoke tests. You don't start deploys by hand.

### What's live

pane's health page shows, for every service, what's live, what's waiting, and whether it's pinned.

### When a deploy breaks

If a deploy fails its smoke tests, deploy puts back the last version that was live, pins it there, and pages you. Nothing new deploys to that service until you unpin it, from pane or with `chores deploy unpin <target>`. Fix forward with a normal change, then unpin.

### Changes that can't be rolled back

A change that drops or renames stored data (a column, a table, a Durable Object class, a stored format) is a **rollback barrier**. It's tagged `rollback-barrier`, needs your review, and must ship with no code changes, after the code stopped using that data. If a deploy after a barrier fails, deploy pins it and pages you instead of rolling back, because the old version can't run against the new data. You fix forward.

### Rolling back yourself

From pane, or `chores deploy rollback <target>`. It takes seconds, because the old build is kept. It pins the service too.

### Stopping everything

`chores deploy freeze` stops every deploy, for incidents and forge failovers. `chores deploy unfreeze` lifts it.

### Infra

Infra changes roll forward. To undo one, approve a revert change. Restoring an old state version is break-glass, and only you do it, with the [break-glass runbook](../runbooks/break-glass-deploy.md).

## Getting help

Open an issue in [deploy/docs/issues](../issues), or ask Claude in the project chat. For a broken deploy you can't fix forward, use the [break-glass runbook](../runbooks/break-glass-deploy.md).
