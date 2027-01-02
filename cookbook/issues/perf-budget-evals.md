---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Cookbook has no performance budget as an eval (PERF-601 in [rules.md](../../performance/docs/rules.md)), so the web wasm grew from 1.76 MB to 2.24 MB between 2026-11-29 and 2026-12-19 without a red result. Add a `ci` eval under COOK-004 that fails when `web`'s release wasm plus JavaScript, brotli compressed, is over a ratchet baseline (572 KB on 2027-01-01, once the recipes left the wasm: 560 KB of wasm and 12 KB of JavaScript, against WEB-304's 600 KB), and, with the `load` kind that landed 2026-12-23 (PR 1920; copy `sparkhill/evals.toml`'s `api-*-under-load`), give `manage_worker`'s `/api/health` and `/api/me` load evals (PERF-101; local p99 today 46 and 61 ms at 10 connections). Evidence in the [perf-budget report](../docs/audits/2026-12-19-performance-perf-budget.md).
