---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The tracing canvas is blurry on phones and tablets: `clearCanvas` sets `canvas.width` to `clientWidth` without `devicePixelRatio`, so on an iPhone (ratio 3) or iPad (ratio 2) the guide lines, demonstration and the learner's own strokes are upscaled bitmaps. Size the bitmap by `devicePixelRatio`, scale the context, and keep pointer and pattern coordinates in CSS pixels so the tracing check (`tracing_check.rs`) is unchanged. Found by the blueeel live-ux audit: [report](../docs/audits/2026-11-29-blueeel-live-ux.md).
