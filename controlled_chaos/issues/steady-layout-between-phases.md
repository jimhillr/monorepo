---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Keep the controls in one place between phases. The game screen is centered vertically and changes height as buttons show and hide, so everything moves by up to about 85 CSS px on a 390 px phone between Draw and Play ([live-ux audit](../docs/audits/2026-11-29-controlled_chaos-live-ux.md), phone-2-game.png vs phone-3-drawn.png). In the audit a tap aimed where the first card had just been landed on empty space, and a fast tap can hit a different card than the one the player saw. Give the stats, hand and action areas fixed heights (reserve room for the full hand and the action button), anchor them to the top, and add a test that the hand's position doesn't change across a turn.
