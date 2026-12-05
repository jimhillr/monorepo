---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Draw the card categories in colour on screen. The README ("Look and display settings") and CHAOS-004 say the eight categories are drawn as a card frame and artwork block in `data-1` to `data-8`, but the hand is plain buttons with the category only in the label text ([live-ux audit](../docs/audits/2026-11-29-controlled_chaos-live-ux.md), desktop-2-game.png). `CardRenderPlugin` (`src/card_render.rs`) only draws visuals for `Card` entities, and the game never spawns any (cards live in the `RulesEngine`), so it never runs in play; the CHAOS-004 evals test the palette functions, not the screen. Give each hand button its category frame (or reuse `spawn_card_visual` for the hand), remove the dead path, and change the eval to check the spawned hand buttons' colours.
