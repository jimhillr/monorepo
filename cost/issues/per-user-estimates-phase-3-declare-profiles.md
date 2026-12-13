---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Per-user cost estimates / Phase 3: declare profiles"
order: 30
added: 2026-12-12
---

Write a `[traffic]` table, with `guess = true` and a note on the reasoning, in the `docs/cost.toml` of every `preview` or `live` product that deploys something (bear_down, cookbook, sparkhill, cahokia, controlled_chaos) and of the shared-plane Workers (sponsor, telemetry; `driver = "suite"`), from what each Worker route actually does per visit. Done when COST-011 is quiet and `cost estimate` uses no default profile for a deployed service. [Plan](../docs/plans/2026-12-per-user-cost-estimates.md#a-traffic-profile-per-service).
