---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Real time / Phase 2: Live scores"
order: 22
added: 2026-12-26
---

Read the game clock and the quarter from BALLDONTLIE's status text. Its Games endpoint has no clock field, so `live/src/balldontlie.rs` leaves `clock` empty and the page shows only the quarter, though the [user guide](../docs/user/rooting-guide.md) promises the clock. The real replies of Friday 2026-12-25 have it in `status`: `6:21 - 3rd`, `End of 3rd`, `Halftime` (every shape seen is in `live/fixtures/balldontlie-games.json`).

1. Fill `clock` from `M:SS - Nth`, and leave it empty for any text that doesn't match, so an unknown shape shows what it shows today.
2. Take `period` from the text too when it names one. Today it is the last quarter with a score field, and whether BALLDONTLIE fills a new quarter's field at its first snap or its first points isn't known. Count disagreements between the two in `reply_check`, as a number only.
3. Overtime's text isn't known yet: no real game has shown one.

The page (`web/src/live.rs`) and the live odds estimate (`web/src/live_odds.rs`) already use `clock` when it is there. Check the estimate with it, since it moves from quarter steps to the real time left. Done when each shape has a test and a game day shows the clock on the page.
