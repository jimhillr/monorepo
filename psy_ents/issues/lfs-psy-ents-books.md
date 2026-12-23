---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Big files in LFS (forge decision 0021)"
order: 70
added: 2026-12-22
---

Move the picture book PDF and PNG files to LFS ([forge decision 0021](../../forge/docs/decisions/0021-big-files-in-lfs-on-our-own-store.md), Migration 2 or 3). Waits for [lfs-gitlab-accepts-pointers](../../forge/issues/lfs-gitlab-accepts-pointers.md): GitLab refuses new LFS files until then. If [PR 1881](https://github.com/jimhillr/monorepo/pull/1881) has not landed: push its objects to the store, remove the LFS opt-out in `psy_ents/.gitattributes`, run `git add --renormalize psy_ents` and commit, so only pointers land. If it landed with ordinary blobs: do the same in a new PR, so new checkouts and partial clones skip the about 276 MB of book files (they stay in main's history). Every later book version adds its PDF and PNG files as LFS files from the start. Done when `chores big-files` passes on `psy_ents/` and a fresh clone fetches one book PDF from the store.
