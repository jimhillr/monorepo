---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 60
blocked_by: [sponsor/issues/requirements-and-evals.md]
added: 2026-12-07
---

Add the performance domain's load eval for the portal's routes (PERF rules, performance decision 0002): oha against `wrangler dev` on the runner for `GET /<app>` and `POST /go` with the seat off (no Stripe call), with a p95 budget, and the requirements file plus evals.toml the evals standard asks for (SPON-xxx: pages carry the from tag, unknown apps 404, limits enforced, no script). Never point load at the deployed Worker (PERF-201). $0.
