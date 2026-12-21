---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-21
---

On a phone or tablet the canvas draws with the first finger that touches it and ignores every other touch until that finger lifts ([canvas_js.rs](../blue_eel/src/canvas_js.rs), tested in [touch.spec.ts](../blue_eel/e2e/touch.spec.ts)). So a palm that lands after the drawing finger is ignored, but a palm that rests on the canvas *before* the finger touches draws a dot and keeps the finger from drawing until the palm lifts. Children often rest a hand on the screen first (SPRK-007). Find a rule that tells a resting palm from a drawing finger without a real device to hand, for example a touch that has not moved when a second one lands hands the stroke over and its dot is wiped, or a large `Touch.radiusX` where the browser reports one; add a test in `touch.spec.ts` for a palm that lands first; and check it by hand on a real iPhone or iPad.
