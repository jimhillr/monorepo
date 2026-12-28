---
kind: todo
priority: priority
tags: [agent-generated]
epic: Provable picks
order: 41
blocked_by: [bear_down/issues/provable-4-the-list-on-picks.md]
added: 2026-12-28
---

[Decision 0030](../docs/decisions/0030-picks-have-versions-and-a-score.md) gives the picks a version. Two things are left once Picks shows the proven sides. (1) Every guide, past weeks included, says which version made its picks: this week's guide has it in `proven.version` ([rooting-json.md](../docs/rooting-json.md)); the published record is to keep it with each week as it keeps `model` today. (2) Going back works for the site as a whole: until version 1's estimates are removed (verifiable-2), one constant in `clinch/src/version.rs` says whether Picks shows version 1 or the proven picks, and a test builds the page both ways.
