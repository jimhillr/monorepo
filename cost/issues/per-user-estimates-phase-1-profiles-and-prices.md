---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Per-user cost estimates / Phase 1: profiles and prices"
order: 10
added: 2026-12-12
---

Add the `[traffic]` table (driver, signed_in_share, guess, notes, per_user, fixed) to the `docs/cost.toml` model in `cost_model`; add `cost/pricing/` with `scales.toml` (MAU per product at Now, 5x, 100x: 1,000, 5,000, 100,000 unless Jim changed it), `default-traffic.toml` and one priced file per vendor (Cloudflare first: Workers Paid, D1, KV, R2; then Auth0 and PostHog), each number re-checked on the vendor's page with `source` and `checked`. Add COST-011 (a `preview` or `live` product that deploys a Worker or Pages site has no `[traffic]`, warning) and extend COST-008's 180-day staleness to pricing files. Done when `cost check` parses them all and the rules have tests. Design: [plan](../docs/plans/2026-12-per-user-cost-estimates.md), [decision 0004](../docs/decisions/0004-per-user-cost-estimates.md).
