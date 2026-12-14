---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Odds on events / Phase 3: Odds API"
order: 30
added: 2026-12-14
---

Serve the odds from the API ([decision 0019](../docs/decisions/0019-odds-computed-on-events-served-by-the-api.md) point 4). Builds on the odds tables ([live/src/odds.rs](../live/src/odds.rs), `bear_down_odds` and `bear_down_odds_current`). The API Worker ([live/src/routes.rs](../live/src/routes.rs), on `api.bear-down.jimhillr.com` once [live-scores-api-host](live-scores-api-host.md) lands) answers `GET /v1/odds/<team>.json` from the current key's row and `GET /v1/odds/<team>/<inputs>.json` for a past one, with `ETag` set to the key and `Cache-Control` short enough that a new final shows within a minute. Declare both in [api.toml](../docs/api.toml) as `site-only` with `sources = ["nflverse"]` and add an nflverse `[[source]]` (CC-BY-4.0, `api_resale = true`), so `cost api-check` passes. Once the key is served, have the [game-day workflow](../../.github/workflows/bear-down-gameday.yml)'s check pass it to `bear_down stale --current` (it takes a path or URL), so a run whose D1 write failed is redone; the check job holds no Cloudflare token today. Never answer a `provisional` row on an endpoint that is or will become `monetized` (decision 0019 point 5). Add the routes' load eval (PERF rules) and their `[traffic]` in [cost.toml](../docs/cost.toml) (about 32 requests per MAU a month, cost decision 0004).
