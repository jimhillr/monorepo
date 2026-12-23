---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Big files in LFS (forge decision 0021)"
order: 37
added: 2026-12-23
---

Make GitLab accept commits whose Git LFS files are only in our own store ([forge decision 0021](../docs/decisions/0021-big-files-in-lfs-on-our-own-store.md)). Found in the relay's live check on 2026-12-23: GitLab refused the relay's copy of a branch with two new LFS pointers (`GitLab: LFS objects are missing`, pre-receive hook declined), while GitHub took it. GitLab looks only in its own LFS store ([its issue 40616](https://gitlab.com/gitlab-org/gitlab-ce/issues/40616)), so the gate's push of such a change to GitLab's `main` should be refused the same way: **land no change that adds LFS files until this is done**. Our three PDFs already on `main` are not affected.

The likely fix is to turn Git LFS off for the GitLab project (`lfs_enabled = false`), which should stop the check; confirm that in GitLab's docs first. It also stops LFS downloads from GitLab, which nothing needs any more: the existing files are in our store and `.lfsconfig` points there. Set it in code, in the `gitlab` stack of [iac-phase-5-gitlab-stack](../../issues/iac-phase-5-gitlab-stack.md), not by hand. Also check what the gate does if GitLab refuses after GitHub took the commit. Done when a `claude/*` branch with a new LFS file, pushed with `chores creds push`, gets `relay: GitLab has the same head`.

Cost now, at 5x and at 100x: none.
