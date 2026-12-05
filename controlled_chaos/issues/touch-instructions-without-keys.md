---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Don't tell touch players to press keys. On a phone the screen says "Tap Draw card or press SPACE" and "Tap a card or press 1-4 to play it" ([live-ux audit](../docs/audits/2026-11-29-controlled_chaos-live-ux.md), phone-3-drawn.png), and card labels start with "[1]" key hints. Switch the wording to tap-only (and drop the key numbers from the labels) once the game has seen a touch event, or on Android, and keep the keyboard hints on desktop. Update the `instructions_` tests and the user guide's controls table.
