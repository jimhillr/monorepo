---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Cheapest way to watch / Phase 3: Page"
order: 35
added: 2026-12-06
---

BEAR-013 asks that every hand-entered broadcast shows its source and the date it was checked. The "Watch every game" section shows each price's source and date, but not each game's: the `watch` games in [rooting-json.md](../docs/rooting-json.md) carry only their outlets. Add `source` and `checked` from `data/broadcasts/<season>.toml` to the games the season file lists (null for the Sunday afternoon rule, which the page names as "the league's CBS and FOX rule"), and show them on the game line. [Plan](../docs/plans/2026-12-cheapest-way-to-watch.md).
