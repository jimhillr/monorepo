---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Cheapest way to watch / Phase 5: Flex risk"
order: 54
added: 2026-12-22
---

The flex model predicts moves into and out of the night windows, but not Sunday afternoon "cross-flexes": the league moving a game from CBS to FOX or back, same day, to balance the networks. For an in-market fan whose plan has only one of the two networks, that loses the game or adds a month of the other ($8.99 or $19.99), the same harm Jim raised on 2026-12-22. Wikipedia's "Scheduling changes" sections (CC BY-SA 4.0; not NFL.com) name several a season in 2014 to 2019, and the 2024 article says the league has cross-flexed more since 2023, with some seasons listed in tables rather than text. Collect them into data/flex (season, week, game, from, to), check how often a fan's plan lost a game to one, and if it matters add a cross-flex chance per Sunday afternoon game to `FlexModel` and `flex_risk` (core/src/watch/flex.rs, flex_risk.rs), shown like the other moves.
