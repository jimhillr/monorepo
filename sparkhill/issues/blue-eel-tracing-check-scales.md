---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`tracing_check/points.rs`'s shape check (`off_share`) compares every resampled point of the learner's ink with every point of the pattern's, both ways, so its cost grows with the square of the ink's length. Native, a release build took 1.5-2.1 ms for one letter and 16.8 ms for "have" with a dense recording (6,030 points); wasm on a slow phone is several times slower, and a longer word or a sequence of the learner's own could take the check past the 200 ms INP target. Put the pattern's points in a grid of `SHAPE_TOLERANCE`-sized cells (only the 9 cells around a point need checking) or stop counting once `OFF_SHAPE_SHARE` is exceeded, keep the results identical (the SPRK-003 tests), and add a test that times a five-letter word. Also parse each pattern once rather than `patterns_json` serializing it and `recording_matches` parsing it back on every check. Evidence: [the perf-budget audit](../docs/audits/2026-11-29-performance-perf-budget.md).

Update 2026-12-06: the `curves` check (`tracing/src/tracing_check/curves.rs`) resamples every stroke to 48 points, so its cost grows with the number of strokes, not the ink: its test `a_dense_five_letter_word_is_checked_quickly` checks "wings" from 6,720 points in about 1.5 ms (release, native). This issue is now only about `points` (`tracing_check/points.rs`) for as long as it is the default; drop it if [tracing-default-becomes-curves](tracing-default-becomes-curves.md) lands first.
