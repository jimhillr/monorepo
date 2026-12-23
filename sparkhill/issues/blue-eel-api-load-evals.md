---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Give Blue Eel's API Worker its load evals ([performance rules](../../performance/docs/rules.md) PERF-102 to PERF-104). AGENTS.md asks each PR that adds a Worker route to add its load eval, and Blue Eel has none, so the routes added since had nowhere to put one. Set up `mise run perf` for `blue_eel_manage_worker` as `../../tofu_state/evals.toml` and its `mise.toml` do (oha against a local `wrangler dev` with a D1 seeded from `perf/seed.sql`). Most routes need a signed-in expert, guardian or educator, so the seed step also needs a local token issuer, as `blue_eel/e2e/test-tenant.ts` is for the browser tests. Start with `/api/health`, `/api/me`, `/api/start`, `/api/whats-new`, `/api/questions`, `/api/feedback` and a refused call, warning only for the first week (PERF-603). About 1 session, $0.
