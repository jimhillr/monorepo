---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Prediction model
order: 47
added: 2026-12-21
---

`record.json` now scores the season's game picks by where each last published chance came from (`by_source`: `line`, `elo`, `unknown`; [format](../docs/rooting-json.md#the-record)), since the backtest scores line and Elo chances very differently ([scorecard](../docs/model-scorecard.md)). Split the "Our game picks" table in How it works (`web/src/accuracy.rs`) into a betting-line table and an Elo table once the season has enough scored Elo-only games to show (say 30), and keep one table until then. Wait for the redesign's fewer-plainer-words change (PR 1826), which rewrites that section, so the two don't collide. How it works is also prerendered into its own page by `cli/src/places/how.rs` (decision 0021 step 5): split the table there too, and refresh `web/tests/fixtures/prerender/` (`BEAR_DOWN_BLESS=1 cargo test -p bear_down_cli places`).
