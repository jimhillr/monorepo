---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Arithmetic that overflows 64 bits silently wraps: `function main() { 9223372036854775807 + 1 }` prints `-9223372036854775808` with status 0. LANG-002's why says a silently wrong program hides the mistake, but its Accept line and the user guide say nothing about overflow. Use LLVM's `llvm.sadd/ssub/smul.with.overflow` intrinsics in `compile_binary` (`src/codegen.rs`) and report "integer overflow" through the runtime-error path division by zero uses ([`src/runtime.rs`](../src/runtime.rs): a new `RuntimeError` variant and code), from `run` and from executables `build` writes. Add overflow to LANG-002's Accept line, with a test and a transcript. Found by the [requirements-reality audit](../docs/audits/2026-11-29-small_products-requirements-reality.md).
