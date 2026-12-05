---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-05
---

On the Super Bowl list, each pick also shows its playoff swing (decision 0002), but `web/src/main.rs` builds it with `swing_percent(game.playoffs.swing)`, which always prints `+` and the absolute value (`data.rs`), whichever team the playoff swing favours. In the committed week 12 `rooting.json`, this week's #1 game says "Root for the Seattle Seahawks, +1.5% Super Bowl odds, +1.4% playoff odds", while the Make the playoffs list says to root for the 49ers: a Seahawks win *lowers* the Bears' playoff odds by 1.4 points. It is the only game this week where the two goals disagree, and it is the top card. Show the playoff swing with its sign relative to the picked team ("−1.4% playoff odds") and a short word for why the goals pull apart, or leave it out when they disagree; add a unit test with this game and a Playwright check on the fixture. The [user guide](../docs/user/README.md#how-to-read-this-weeks-rooting-list) says the extra number shows "how much it moves the Bears' playoff odds", so check its wording too. Found by the bear_down actor's live-ux audit: [report](../docs/audits/2026-12-05-bear_down-live-ux.md).
