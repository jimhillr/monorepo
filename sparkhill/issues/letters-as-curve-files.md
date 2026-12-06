---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 30
added: 2026-12-05
---

Store each letter as curves in its own SVG file ([the tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md), design section 1). (1) A one-off Rust command that fits cubic Bézier curves to each stroke of `webapp/src/patterns.json`, splitting at sharp corners, and writes `webapp/letters/lower-a.svg` to `upper-z.svg`: one `<path>` per stroke in writing order, only move-to and cubic commands, in line units (cap line y = 0, base line y = 100, leftmost ink x = 0). The prototype got 312 segments and about 10 KB from 7,577 points and 174 KB; it drifted up to 2.9 units at corners, so hold every original point within 1 unit. (2) A reader that parses the files into strokes of curves, bundled with `include_str!` so nothing is fetched at runtime (SPRK-002). (3) Tests: every file parses, uses only those commands, has the same number of strokes and the same stroke starts and ends as its pattern within 1 unit, and stays within the guide lines' range. (4) A generated contact sheet of all 52 letters on their guide lines for the experts to review (a build output or a docs page, never hand-edited). Decide between the `kurbo` crate and our own curve maths by what each adds to the release download, and say which in the PR. (5) Feed the `curves` check (`webapp/src/tracing_check/curves.rs`, which today reads the strokes of `patterns.json`) from the curve files, sampled along each curve, and keep its scorecard column with no new wrong answers. `patterns.json` stays until [demonstration-drawn-from-curves](demonstration-drawn-from-curves.md) and [tracing-default-becomes-curves](tracing-default-becomes-curves.md) land.
