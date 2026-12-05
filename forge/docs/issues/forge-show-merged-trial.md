---
kind: todo
priority: priority
tags: [agent-generated]
epic: Merged, not closed
order: 10
added: 2026-12-05
---

Turn on SHOW_MERGED in forge/merger/wrangler.toml with a one-line PR and check the next GitHub landing shows Merged by jimhillr-gate[bot], with merge_commit_sha equal to main on both forges, as the trial in [merged, not closed](../research/2026-12-merged-not-closed.md#trial-and-rollback) says. Watch for pull request workflows started on the moved head and skip them if they appear. If GitHub refuses the two-ref push or leaves the pull request open, set it back to "0" and record what GitHub did in the research note. Done when three landings in a row show Merged and pane's Acknowledge page lists them.
