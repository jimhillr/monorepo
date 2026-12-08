---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Make the game fill a phone screen. On a 390x844 phone the whole game sits in the middle third of the screen with 12 to 16 px text, the bottom third empty, and on the start screen the title wraps left-aligned ([live-ux audit](../docs/audits/2026-11-29-controlled_chaos-live-ux.md), phone-1-splash.png, phone-2-game.png). Scale the UI to the window (Bevy's `UiScale` from the window's shorter side, capped on desktop), keep touch targets at least 48 px, center the wrapped title, and add a phone-sized check to the smoke script's screenshots.
