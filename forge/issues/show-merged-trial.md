---
kind: todo
priority: priority
tags: [agent-generated]
epic: Merged, not closed
added: 2026-12-20
---

Check that gate-landed changes show Merged on both forges, now that `SHOW_MERGED = "1"` ([forge decision 0018](../docs/decisions/0018-gate-landed-changes-show-merged.md#trial)). The first GitHub trial failed: with the REST API path the branch moved after main, and #1916 and #1954 stayed Closed (the 2026-12-23 [amendment](../docs/decisions/0018-gate-landed-changes-show-merged.md#amendment-on-github-the-branch-moves-before-main-2026-12-23) moves the branch first). For the first three GitHub landings after the merger deploys that amendment, and the first GitLab MR landing: the change shows Merged by the gate (`chores creds change status <branch>` says `merged`), its merge commit equals main on both forges, the merger log says `took main and ... together`, and no pull request workflow or MR pipeline did work on the moved head. Pane's Acknowledge page should list the GitHub ones. If a forge leaves a change open or only closed, record what it did in [merged, not closed](../docs/research/2026-12-merged-not-closed.md) and set `SHOW_MERGED = "0"` if it misbehaves. Done when those landings show Merged with no extra CI.
