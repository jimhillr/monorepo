---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-29
---

Blue Eel's browser tests can fail when two of them build the API Worker at once. `blue_eel/e2e/manage-worker.ts` holds a lock around its own `worker-build --release`, but the `wrangler dev` it starts next runs the same build again (`[build]` in `blue_eel_manage_worker/wrangler.toml`) with no lock, in the same `build/` folder. When another test's build cleans that folder first, `wasm-opt` stops with "Failed opening output file ... build/.tmp/index_bg.wasm-opt.wasm". Seen once on 2026-12-29 in `whats-new.spec.ts`, 1 of 453 tests, which passed alone. Hold the lock until `wrangler dev` answers, or build once before the tests and start `wrangler dev` with no build of its own.
