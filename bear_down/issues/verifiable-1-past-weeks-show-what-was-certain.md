---
kind: todo
priority: priority
tags: [agent-generated]
epic: Only what can be checked
order: 10
added: 2026-12-27
---

Point 3 of [decision 0028](../docs/decisions/0028-only-what-can-be-checked.md). A past week has no "What's certain" box: its guide's `clinch` is null, for every team and week looked at on the live site on 2026-12-27. The archive writes each guide as `Rooting::new` made it (`clinch: None` in `cli/src/rooting.rs`); only the current week gets `crate::clinch::refresh` (`cli/src/odds.rs`). Work it out from the results before that week, for all 32 teams, and check that no later score leaks in. Weeks already in the archive are kept, not rebuilt (`--archive-keep`), so say how the old ones get it. Measure the time first: early weeks have the most games left, and the build must not slow by more than a minute. Picture of a past week at phone and desktop sizes.
