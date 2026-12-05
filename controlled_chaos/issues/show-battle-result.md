---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

Show each battle's result. After the player attacks, the CPU defends at once and the screen jumps to "Turn over. Tap End turn...": the CPU's defending card and who won are never shown, so the player only sees Life and Happiness change ([live-ux audit](../docs/audits/2026-11-29-controlled_chaos-live-ux.md), phone-4-attacked.png). `instructions_text` in `src/game.rs` has no battle-result line for the End phase, and the user guide's Battle step promises the outcome. Keep the last battle on screen ("CPU defends with Flood (2): you win, CPU loses 1 Life") until the next action, in both directions, and add a CHAOS-003 eval ("the screen says ... why") that checks the text after a battle.
