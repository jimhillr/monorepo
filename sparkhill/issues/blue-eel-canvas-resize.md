---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

Turning a phone or tablet while practising breaks tracing: the canvas bitmap keeps its old size while its CSS box grows (iPhone 13 portrait to landscape: 342x446 bitmap shown at 796x446, its bottom 277 px below the screen), the guide lines and letter run off-screen, and tracing the letter exactly where it is shown gets "Try again!". `canvas_js.rs` sizes the canvas only in `clearCanvas` and has no `resize` or `orientationchange` handler. Refit the canvas (and redraw the demonstration or marks) on resize, and add a Playwright test that rotates mid-letter and still passes a right tracing (SPRK-003, SPRK-007). Found by the blueeel live-ux audit: [report](../docs/audits/2026-11-29-blueeel-live-ux.md).
