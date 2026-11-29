# forge user guide

## Who it's for

Jim and any human collaborator.

## Getting started

There is nothing to install to use a forge. The [README](../../README.md) links the mission, roadmap, decisions and runbooks, including the GitLab level 2 steps.

## How to

### Where the code lives

Until phase 3, GitHub (`jimhillr/monorepo`) is the primary, and GitLab (`jimhillr/monorepo`) is a standby mirror. After phase 3, each stream of work has a home host. Every host holds the same main, which only the merge gate writes.

### Reviewing and merging

- Phases 0 and 1: review on whichever host the PR or MR is on. On GitLab, only you can merge to main.
- Phase 2 and later: approve with a signed approval. The gate merges and mirrors, and its status must be green on every host.

### If a host goes down

Follow the failover runbook in decision 0001. Freeze agent work, check the last mirrored SHA, move that stream to the next host in the order (third host, then GitHub, then GitLab), and update the cloud environment secrets and network allow list.

### Backups

Main is mirrored on every merge. The nightly encrypted backup of the full forge, including PR discussion, goes to a locked R2 bucket that nobody can delete from during the lock period.

## Getting help

Open an issue in [forge/docs/issues](../issues), or ask Claude in the project chat. If a host is down, start with the failover runbook in decision 0001.
