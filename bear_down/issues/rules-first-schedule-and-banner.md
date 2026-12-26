---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-25
---

Point 5 of [decision 0024](../docs/decisions/0024-rules-first-then-ratings-then-odds.md), after [the picks](rules-first-picks-without-percentages.md). On Schedule say the pick and the favorite in words, without "+0.54%" or win chances (`web/src/week_ahead.rs`, `cli/src/places/schedule.rs`). In the header after a win say what became certain ("Magic number down to 3", "In the playoffs") in place of the move in Super Bowl odds (`cli/src/banner.rs`), and update BEAR-018 and BEAR-023 with their evals.
