---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Big files in LFS (forge decision 0021)"
order: 40
added: 2026-12-22
---

Move the LFS objects already on main to the new store, then point every clone at it ([forge decision 0021](../docs/decisions/0021-big-files-in-lfs-on-our-own-store.md), Migration 1). A one-time GitHub Actions job (its `GITHUB_TOKEN` can read the repo's LFS) runs `git lfs fetch --all` and `git lfs push --all` to the new store (through the relay's route from to-do 30, since CI OIDC tokens only read the store's `/ci` door), checks every hash, and records in the job summary which objects GitLab's LFS store also had (`git lfs ls-files --all` against a GitLab clone). Only after that, the same PR (or the next) sets `url` and `locksverify = false` in the root [.lfsconfig](../../.lfsconfig), keeps `fetchexclude = *`, and updates the LFS sections of the root README and [toolchain.md](../../standards/docs/toolchain.md). Today that is three PDFs (63.2 MB, 12.4 MB, 0.25 MB). Done when a fresh clone from each forge fetches all three from the new store and their pointers are unchanged.
