---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

In a clone whose `origin` is the relay (`https://jimhillr-secrets.jim-hill-r.workers.dev/git/monorepo.git`), `chores screenshots publish` writes picture links to `github.com/git/monorepo`, which doesn't exist, instead of `github.com/jimhillr/monorepo`, so the PR description shows broken pictures. `forge()` in `src/screenshots/publish.rs` takes the last two parts of the remote's path as `owner/name`, and the relay's path is `/git/monorepo`. Read the relay's address as `jimhillr/monorepo` on the forge the relay picked for the branch, and add the relay's URL to the `remotes_name_their_forge` test. Found while working on [PR 2053](https://github.com/jimhillr/monorepo/pull/2053).
