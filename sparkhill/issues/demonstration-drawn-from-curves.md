---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 40
added: 2026-12-05
---

Draw the demonstration from the curve files ([the tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md), design section 1), after [letters-as-curve-files](letters-as-curve-files.md). Rust lays out the letter or word (the one copy of the 15-unit letter gap and the fit to the guide lines) and hands the canvas evenly spaced points along each stroke, so the pen moves at an even speed instead of following the old recording's point spacing. Remove `normalizePattern` and `combinePatterns` from `canvas_js.rs`. The start and end dots, the Pattern and Freeform techniques, `demonstrationPath()` for the Playwright tests and the word fit stay as they are. SPRK-002 says the demonstration is drawn 'from the live app's own recorded pattern': propose its new wording (drawn from Blue Eel's letter shapes, which began as the live app's) in the same PR, which makes it a must-requirement change for Jim's review.
