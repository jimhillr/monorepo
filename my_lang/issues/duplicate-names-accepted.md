---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Two declarations with the same name, and two parameters with the same name, are silently accepted: `function a() { 1 } function a() { 2 } function main() { a() }` prints `1` (the second `a` is quietly renamed by LLVM and never called), and `function main(a, a) { a }` run with `1 2` prints `2`. Both are mistakes LANG-002 should report. In `src/codegen.rs`, refuse a declaration whose name is already in the module and a parameter list with a repeated name, each with a `CodegenError` naming it, plus tests; add both to LANG-002's Accept line and `evals.toml`. Found by the [requirements-reality audit](../docs/audits/2026-11-29-small_products-requirements-reality.md).
