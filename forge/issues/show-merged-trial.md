---
kind: todo
priority: priority
tags: [agent-generated]
epic: Merged, not closed
added: 2026-12-20
---

Check that gate-landed changes show Merged on both forges, now that `SHOW_MERGED = "1"` ([forge decision 0018](../docs/decisions/0018-gate-landed-changes-show-merged.md#trial)). For the first three GitHub landings and the first GitLab MR landing after the merger deploys: the change shows Merged by the gate, its merge commit equals main on both forges, the merger log says `took main and ... together`, and no Pull Request CI run or MR pipeline did work on the moved head (if GitHub still runs Pull Request CI, its payload's base SHA was stale: add a cheap guard job that asks the compare API whether the head is on main). Pane's Acknowledge page should list the GitHub ones. If a forge leaves a change open or only closed, record what it did in [merged, not closed](../docs/research/2026-12-merged-not-closed.md) and set `SHOW_MERGED = "0"` if it misbehaves. Done when those landings show Merged with no extra CI.
