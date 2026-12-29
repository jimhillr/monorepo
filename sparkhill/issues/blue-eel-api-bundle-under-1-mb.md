---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Bring Blue Eel's API back under the 1 MB bundle budget (PERF-701, [rules](../../performance/docs/rules.md)). On 2026-12-24 `wrangler deploy --dry-run` weighed `blue_eel_manage_worker` at 3,393 KiB, 1,031 KiB compressed. Its release profile in [Cargo.toml](../blue_eel_manage_worker/Cargo.toml) has no `strip`, which PERF-703 asks for, so the wasm still carries a 678 KB list of function names. Taking that list out of the built file left about 953 KiB compressed, 7% less.

Add `strip = true` and `panic = "abort"`, or say in the file why not, and check that a crash in `wrangler tail` can still be followed (the names are what a stack trace shows). [bear_down/live](../../bear_down/live/Cargo.toml) has the same gap: 401 KiB compressed, about 361 without the names. Nothing is near Cloudflare's own limit, so this is about startup and headroom. `chores perf check` will hold the budget later ([to-do](../../performance/docs/issues/perf-phase-6-perf-check.md)). Under 1 session, $0.
