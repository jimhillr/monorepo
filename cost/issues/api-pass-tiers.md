---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-14
---

Pass tiers in `docs/api.toml`, from the [pass model amendment](../docs/decisions/0005-product-api-access-and-endpoint-revenue.md#amendment-2026-12-14-every-call-carries-a-pass) (points 11 and 12), accepted by Jim on 2026-12-14. A `monetized` endpoint lists `[[endpoint.tier]]` entries (name, window in seconds, calls per period, period of 10 or 60 seconds); its price is the tier's whole capacity at `price_micro_usd` a call. Add API-010 to `cost api-check`: a `monetized` endpoint needs at least one tier, a period other than 10 or 60 fails, and a `site-only` or `flags` endpoint with tiers fails. Rewrite the categories table in [api.md](../docs/api.md) as the passes each category accepts, and say each Worker binds one Rate Limiting namespace per tier. $0, about 1 session.
