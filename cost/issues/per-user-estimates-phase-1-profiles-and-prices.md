---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Per-user cost estimates / Phase 1: profiles and prices"
order: 10
added: 2026-12-12
---

Most of phase 1 landed with pane's Scale page (pane decision 0004): the `[traffic]` table in `cost_model` (`traffic.rs`), `cost/pricing/` with `scales.toml`, `default-traffic.toml`, `cloudflare.toml` and `auth0.toml`, and the parsers' tests. Left: add `posthog.toml` (apps are analytics-free, so price the free plan's events as a hard limit); add COST-011 (a `preview` or `live` product that deploys a Worker or Pages site has no `[traffic]`, warning) to `cost check`; extend COST-008's 180-day staleness to every pricing file's `checked`; re-check Analytics Engine's price (not re-checked on 2026-12-23). Done when `cost check` parses `cost/pricing/` and the rules have tests. [Plan](../docs/plans/2026-12-per-user-cost-estimates.md), [decision 0004](../docs/decisions/0004-per-user-cost-estimates.md).
