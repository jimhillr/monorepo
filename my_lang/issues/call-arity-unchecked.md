---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

A call with the wrong number of arguments inside a program runs and returns garbage: `function add(a, b) { a + b } function main() { add(1) }` prints a number like `140728068099025` from `my_lang run` (and `one(1, 2, 3)` for a one-parameter `one` is accepted too). `compile_call` in `src/codegen.rs` never compares the argument count with the callee's parameters, and `JitRunner::new` in `src/jit.rs` never verifies the module, while `aot.rs` does (so `my_lang build` rejects the same program with "Incorrect number of arguments passed to called function"). Running invalid IR is undefined behaviour, which also breaks the SAFETY argument of the crate's only `unsafe` block. LANG-002 promises an error for too many or too few arguments. Add a `CodegenError` naming the function, the parameter count and the argument count; verify the module in `JitRunner::new` as `aot.rs` does; add a codegen test and a `tests/cmd/LANG-002-*` transcript, and list them in `evals.toml`. Found by the [requirements-reality audit](../docs/audits/2026-11-29-small_products-requirements-reality.md).
