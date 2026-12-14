---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Odds on events / Phase 1: Inputs key"
order: 10
added: 2026-12-14
---

Give every build one inputs key and rebuild only when it changes ([decision 0019](../docs/decisions/0019-odds-computed-on-events-served-by-the-api.md) points 1 and 2). The key is a hash of every final in `games.csv` (game id and both scores, so a corrected score counts), the betting line of every unplayed game (they move this week's and next week's games and, since [decision 0020](../docs/decisions/0020-ratings-learn-from-the-betting-lines.md), every team's rating), `bear_down_core::MODEL_VERSION` and the simulator's source (the `bear_down/core` tree, from `git rev-parse HEAD:bear_down/core` in CI, or a hash of its files when git isn't there). Write it as `inputs` in `rooting.json` and every `teams/<team>.json` (document it in [rooting-json.md](../docs/rooting-json.md)), and make `bear_down stale` answer `rebuild=true` exactly when the live guide's key differs from the key the inputs make now, or the live guide has none. Keep today's "lists no game although some are left" check. Tests: one per input showing that changing it changes the key, and that the same inputs give the same key. Done when a game-day run with no new final and a deploy that touches only the web crate both skip the simulation.
