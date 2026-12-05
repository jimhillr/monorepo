---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

On a phone, the longer words run off the practice canvas, so they can't be traced. Found by the perf-budget audit's timing run on a `main` build, 390x844 viewport: on `/word?practice=have` the canvas is 342 px wide but `eelCanvas.demonstrationPath()` spans x = -181 to 523, and tracing exactly along it gets "Try again!" for "have" and "fun" ("hi" passes). At 1280x800 all three pass. `fitToCanvas` in `canvas_js.rs` scales a word to the guide lines' height and centres it, but never shrinks it to the canvas width. Scale a word down so its width fits the canvas with a margin (the tracing check is size-independent, SPRK-003), and add a phone-sized Playwright test that traces every default word (SPRK-004). Evidence: [the perf-budget audit](../docs/audits/2026-11-29-performance-perf-budget.md).
