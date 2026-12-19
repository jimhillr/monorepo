---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

Make Blue Eel's Setup links page (`/setup-links`, `src/experts/setup.rs`) fit the screen. Each mode's `select` grows to its longest option ("Whether the letters are stretched to sit on the guide lines: ..."), and because `.setup-mode` is a grid item with the default `min-width: auto`, `max-width: 100%` doesn't hold it: the page runs 839 px past the right edge on an iPhone 13 and 209 px on a 1280 px desktop, the header bar stops at the first screen's width, and the selects render about 22 px tall, under `--ds-target-min`. Add `min-width: 0` to `.setup-mode` (or `grid-template-columns: minmax(0, 1fr)` on `.setup-modes`) in `public/assets/experts.css`, check `.lab-mode` the same way, and add a no-horizontal-scroll assertion for every left-bar view to `e2e/experts.spec.ts` at 390 px. [report](../docs/audits/2026-12-19-blueeel-live-ux.md)
