---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`sparkhill/webapp/Cargo.toml` has no `[profile.release]`, so `dx bundle --release` builds with Cargo's defaults (`opt-level = 3`, no LTO, 16 codegen units, unwinding). PERF-703 and WEB-307 ask for `opt-level = "z"` (or `"s"`), `lto = true`, `codegen-units = 1`, `panic = "abort"` and `strip = true`. Measured on `main`: the wasm goes from 1,140,322 to 801,268 bytes (30% smaller), 265 KB to 217 KB with brotli; Lighthouse mobile LCP goes from 2.73-2.88 s to 2.40-2.56 s and the score from 90-96 to 97-98. Add the profile, check the tracing tests still pass (`panic = "abort"` only changes what a panic does, and the app already warns on `unwrap` and `expect`), and record the new sizes in the audit's numbers. Evidence: [the perf-budget audit](../docs/audits/2026-11-29-performance-perf-budget.md).
