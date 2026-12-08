---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Blue Eel's design system look (the `look` mode, `blue_eel/src/look.rs`) is light only: it sets `data-scheme="light"` because the tracing canvas draws dark ink, guide lines and dots in fixed colors on light paper (`blue_eel/src/canvas_js.rs`). Give the canvas its colors from `--ds-` tokens read with `getComputedStyle`, check the ink and dots against the dark paper (3:1 for the strokes), then drop the forced light scheme so the look follows the device's dark mode like the rest of the design system.
