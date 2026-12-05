---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

LANG-001 promises functions take up to 8 integer arguments, but no test calls a function with more than 2: the 3- to 8-argument arms of the `unsafe` dispatch in `JitRunner::call` (`src/jit.rs`) are never run, and the `jit-runs-programs` eval's description says "up to 4 arguments". Add a JIT test that calls a function with each count from 0 to 8 and checks each parameter lands in its place (for example `function f(a, b, c, d, e, g, h, i) { a + 2*b + 3*c ... }`), plus a `tests/cmd/LANG-001-*` transcript passing 8 arguments to `main`, and fix the eval's description. Found by the [requirements-reality audit](../docs/audits/2026-11-29-small_products-requirements-reality.md).
