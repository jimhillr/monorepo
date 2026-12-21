---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Redesign"
order: 50
added: 2026-12-21
---

Schedule, Watch and How it works are drawn twice: by the app (`web/src/week_ahead.rs`, `week_final.rs`, `watch_view.rs`, `watch.rs`, `accuracy.rs`) and, for their own pages, by `cli/src/places/` in the same markup ([decision 0021](../docs/decisions/0021-one-menu-and-a-place-for-everything.md), step 5). Each label and sentence (the line, win chance, channel, matters and final-score labels, the watch plan's steps and prices, How it works' text and record lines) is written in both, and `tests/prerender.spec.ts` (same words after the swap) and the CLI's fixture test catch a change made in one only. Move the pure helpers that turn data into words into `bear_down_core` (taking plain values, not either crate's serde types) so both call one copy, and keep the markup in each. Done when a word change on any of the three places is one edit.
