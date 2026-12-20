---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Scorecards / Phase 2: pane routes"
order: 20
added: 2026-12-14
---

Serve scorecards from the pane Worker, all behind Cloudflare Access with no bypass ([pane decision 0002](../docs/decisions/0002-scorecards.md), Jim 2026-12-14: "Nothing should be public"): `/scorecards` and `/scorecards/<id>` pages (light, value, rule, thresholds, history, worst projects), `GET /api/scorecards` and `/api/scorecards/<id>` JSON, and `GET /api/scorecards/<id>.svg` rendered in Rust, grey when older than `stale_after`. Values come from the job engine's Durable Object metrics store over a service binding (operate 0003 phase 2 first). Agents and jobs read the JSON with a per-run Access service token minted by secret management, declared and approved in pane (iam 0001). Add a test that every route answers 401 or 403 without an Access token, and load evals for the routes (PERF rules).
