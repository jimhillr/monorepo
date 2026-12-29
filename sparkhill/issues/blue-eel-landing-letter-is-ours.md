---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Draw the home page's letter in Blue Eel's own shape. The first letter a visitor sees is an italic b in Georgia, or whatever serif the device has, on three lines that don't fit it, while the practice screen teaches an upright b on four guide lines (cap, mean, base and beard). A teacher or handwriting expert judges the app by this picture. Replace the `text` element of `GuideLines` in [home.rs](../blue_eel/src/pages/home.rs) with the letter's strokes from the app's letter shapes, on the practice screen's four lines and colors, with no image file, and keep the prerendered page in step. Found by the [2026-12-24 visit as a newcomer](../docs/audits/2026-12-24-anonymous_visitor-anonymous-visit.md).
