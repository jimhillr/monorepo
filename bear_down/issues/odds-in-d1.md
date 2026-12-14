---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Odds on events / Phase 2: Odds in D1"
order: 20
added: 2026-12-14
---

Keep every computation's odds in Bear Down's own D1 database ([decision 0019](../docs/decisions/0019-odds-computed-on-events-served-by-the-api.md) points 3 and 7). Builds on the inputs key ([inputs.rs](../cli/src/inputs.rs)). Add a migration in [live/migrations](../live/migrations) for `bear_down_odds` (`inputs`, `team`, `season`, `week`, `model`, `computed_at`, `provisional`, `guide` JSON in the shape of `teams/<team>.json`; triggers refuse update and delete, as `bear_down_record` does) and a one-row `bear_down_odds_current` naming the current key. After the simulation, the release step and the game-day run write the 32 rows in one batch with `wrangler d1 execute` and the deploy token (as the record read does in [cloudflare/mise.toml](../cloudflare/mise.toml)), then set the current key; a failed batch leaves the old key current. The game-day run then needs no deploy to update the odds. `bear_down stale` compares against the current key in D1. Without a token (a PR's ci, a local build) the step is skipped and says so. Update [isolation.md](../docs/isolation.md) (export step) and [cost.toml](../docs/cost.toml) (rows written).
