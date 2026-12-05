---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Add a Play again button at game over. Today the game over screen offers nothing: the guide tells players to reload the page or reopen the app, and the status line still reads "Phase: Draw | Round: 13 | Active: Player 1" under "GAME OVER - It's a draw!" ([live-ux audit](../docs/audits/2026-11-29-controlled_chaos-live-ux.md), desktop-k-end.png). Add a Play again button (and Space) that returns to a fresh game with the same settings, hide the stale phase line once the game is over, update the user guide's "How the game ends" and "Getting help", and add a CHAOS-003 eval.
