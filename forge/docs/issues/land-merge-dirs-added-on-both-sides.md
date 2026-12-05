---
kind: fix
priority: priority
tags: [agent-generated]
epic: Land safety
order: 15
added: 2026-12-05
---

The gate refuses to land a change when the branch and main both added the same new directory, even when they added different files in it. [PR 1210](https://github.com/jimhillr/monorepo/pull/1210) was approved at 21:42 UTC on 2026-12-05 and its lease 247 failed at 21:45 with "this branch and main both changed genai/docs/decisions (added on both sides)", because [PR 1209](https://github.com/jimhillr/monorepo/pull/1209) had just added `genai/docs/decisions/` with other files. Nothing told the PR, so it sat approved for 90 minutes until someone asked why.

In [forge/merger/src/trees.rs](../../merger/src/trees.rs) the `(None, Some(dir), Some(dir))` arm returns an error, though its comment says "merge it from empty". Merge it from an empty base tree instead (call `merge_dir` with the empty tree as the base), so two new directories with different files combine and the same path added on both sides with different contents still fails. Add tests for both. Telling the PR why a lease failed is [forge-gate-queue-visible](forge-gate-queue-visible.md).

Done when a change that adds files to a directory main also just created lands without a branch update.
