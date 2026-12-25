---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 2: tablets"
order: 60
added: 2026-12-24
---

Make tracing right with a pen on tablets ([decision 0009](../docs/decisions/0009-native-apps.md) item 5). Apple Pencil and Android pens arrive as touches marked `stylus` in the canvas (`blue_eel/src/canvas.js`): once a pen has drawn, fingers and palms stop drawing until the pen has been away a while, and the system's own handwriting and pen gestures don't take the stroke. Test the rules in Rust or Chromium with made-up pen events, on the web too, since the same code serves it. Then ask Jim, with a human task and a runbook like `check-blue-eel-touch-on-iphone`, to try a real iPad with a Pencil and a real Android tablet with a pen.
