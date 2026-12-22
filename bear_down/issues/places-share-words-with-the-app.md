---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Redesign"
order: 50
added: 2026-12-21
---

Schedule and Watch are drawn twice: by the app (`web/src/week_ahead.rs`, `week_final.rs`, `watch_view.rs`, `watch.rs`) and, for their own pages, by `cli/src/places/` in the same markup ([decision 0021](../docs/decisions/0021-one-menu-and-a-place-for-everything.md), step 5). Each label and sentence (the line, win chance, channel, matters and final-score labels, the watch plan's steps and prices) is written in both, and `tests/prerender.spec.ts` (same words after the swap) and the CLI's fixture test catch a change made in one only. How it works already shares one copy: `bear_down_core::words::how` holds its words as constants and pure functions taking plain values, and `web/src/accuracy.rs` and `cli/src/places/how.rs` keep only their markup. Do the same for Schedule (`words::schedule`) and Watch (`words::watch`). Done when a word change on any of the three places is one edit.
