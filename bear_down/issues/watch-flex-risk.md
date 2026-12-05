---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Cheapest way to watch / Phase 5: Flex risk"
order: 50
added: 2026-12-05
---

Build the flex model from the [plan](../docs/plans/2026-12-cheapest-way-to-watch.md#flexed-games): `bear_down/data/flex/history.csv` with every flexed game since 2006 (from and to window, announcement date, source), per-game flex chances in `bear_down_core` from base rates by week and window times a stakes factor from the simulator's playoff odds, a Brier score eval on held-out seasons, and in the solver the expected flex cost plus the robust plan. The page shows "$X today, about $Y more expected from flexes" and names games over 10% likely to move to an outlet the plan lacks. Recheck the flex rules for the season first. Needs phases 2 and 3.
