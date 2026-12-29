---
kind: todo
priority: backlog
tags: [agent-generated]
epic: CI minutes
order: 72
added: 2026-12-29
---

The Rust tests that run a Worker under `wrangler dev` build it twice: once with `worker-build --release`, then again when `wrangler dev` runs `[build]` from `wrangler.toml`. The second build is about 30 seconds even when nothing changed (measured on Blue Eel's API Worker, 2026-12-29), because `wasm-opt` runs again. Serve from a copy of `wrangler.toml` without `[build]`, as `evals.sh perf` and [Blue Eel's browser tests](../../sparkhill/blue_eel/e2e/manage-worker.ts) do, in `auth_sdk/account_worker`, `bear_down/live`, `cookbook/manage_worker`, `deploy/service`, `pane/cloudflare` and `sparkhill/blue_eel_manage_worker`. Check each first: not every one is known to start `wrangler dev` with `[build]` in place.
