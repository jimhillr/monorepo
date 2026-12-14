---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Scorecards / Phase 2: pane routes"
order: 20
added: 2026-12-14
---

Serve scorecards from the pane Worker ([pane decision 0002](../docs/decisions/0002-scorecards.md)): `GET /scorecards/<id>.svg` (a badge rendered in Rust, edge-cached 5 minutes, grey when older than `stale_after`), `GET /scorecards/<id>.json`, and a `/scorecards/<id>` page behind Access with the rule, thresholds and history. Values come from the job engine's latest-run cache over a service binding (operate 0003 phase 2 first). The Access bypass for the two public routes is a permission change (iam 0001): declare it in infra, add both routes to the public surfaces inventory, and answer 404 for scorecards with `public = false`. Add load evals for the routes (PERF rules).
