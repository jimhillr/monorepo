---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The practice page doesn't fit the screen. Its column is `height: calc(100vh - 80px)` inside `main`'s 16 px padding and the body's default 8 px margin, so every page scrolls (by 20 px on an iPhone 13 in portrait, where the canvas bottom sits under the toolbar), and on a phone in landscape the writing area is only 150 px tall with the beard line cut off. Use `100dvh`, zero the body margin and give the canvas a sensible minimum height (or lay out header and buttons beside the canvas in landscape), and check it at phone, tablet and desktop sizes in both orientations (SPRK-007). The ✓ button's larger font also shifts the canvas 7 px when Ready changes to ✓. Found by the blueeel live-ux audit: [report](../docs/audits/2026-11-29-blueeel-live-ux.md).
