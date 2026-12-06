---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-05
---

Found on [PR #1151](https://github.com/jimhillr/monorepo/pull/1151), 2026-12-05. Sibling of land-merge-dirs-added-on-both-sides (the same silent refusal, another cause).

Jim approved #1151 at 20:28 and 21:17 UTC with every check green and GitHub saying mergeable `clean`, but the gate didn't land it for about three hours while it landed newer PRs. The branch was 76 commits behind main, and main had added lines right next to the PR's edits in `chores/src/main.rs` (a `mod` list) and `chores/README.md` (a table row). `git merge-tree` merges them cleanly; the coordinator's own line merge (`swap` in forge/merger/src/land_glue.rs) most likely counted them as a conflict and waited for a new head. Merging main into the branch fixed it. Nobody was told: no comment on the PR, so the approval looked stuck.

Fix both halves: (1) merge adjacent but non-overlapping hunks the way git's 3-way merge does, with a test from this case; (2) whenever a lease ends in a conflict or a wait for a new head, comment once on the PR with the reason and the file, as the stop comment does, so an agent or Jim can act.

Done when a change whose only overlap with main is adjacent lines lands, and a real conflict gets one comment naming the file.
