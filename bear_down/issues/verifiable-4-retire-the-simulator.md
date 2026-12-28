---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Only what can be checked
order: 40
blocked_by: [bear_down/issues/verifiable-2-season-odds-leave.md, bear_down/issues/verifiable-3-how-it-works-is-the-proof.md, bear_down/issues/rules-first-live-games.md]
added: 2026-12-27
---

Point 4 of [decision 0028](../docs/decisions/0028-only-what-can-be-checked.md), last. Nothing on the site reads an estimate any more, so take out what makes them: the simulator, Elo, the reading of betting lines, the second opinions, the backtest and its scorecard, the live chance model, and the odds fields of [rooting.json](../docs/rooting-json.md), with BEAR-007. The seeding and tiebreaker code stays: clinching uses it. First list who else reads each field and endpoint. [paid-live-predictions-api](paid-live-predictions-api.md) would sell these odds, so ask Jim whether that plan ends too. Deleting live rows, the odds container or any other infrastructure for good needs its own yes from Jim.
