---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Per-user cost estimates / Phase 2: cost estimate command"
order: 20
added: 2026-12-12
---

Add `cost estimate` to the `cost` CLI, with the logic as pure functions in `cost_model`: per scale, multiply each profile's `per_user` by its users (own, suite or none) and add `fixed`; sum per account (promoted products on their own); compare with `limits.toml` free limits (daily limits against the peak day when a profile sets `peak_day_share`); pick the cheapest priced plan past them, or print 'past free, no price'; price in whole cents; attribute each charge to services by share of its metric, largest remainder, so services sum to the total. Output the Cost at scale Markdown table, a per-service breakdown, guessed profiles and any vendor over its `cost/budgets/` budget; `--json`, `--add <profile|default>`, `--new-products <n>`. Done when the plan's worked example is a test. [Plan](../docs/plans/2026-12-per-user-cost-estimates.md#the-command).
