---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 20
added: 2026-12-05
---

Make the tracing check return what it measured, not one yes or no ([the tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md), design section 2). In `webapp/src/tracing_check.rs`: a `Verdict` with a pass flag and a list of reasons (wrong number of strokes, wrong order, wrong direction, off shape, wrong size, off the lines) and the measures behind them; a small interface every check implements, taking the letters and the recording; and today's check moved behind it unchanged (it can only report size, lines, stroke ends and shape). `recording_matches` keeps its signature for the practice component. Split the file so each check is its own module (small files, AGENTS.md). No change to what passes: the SPRK-003 tests and the scorecard stay identical.
