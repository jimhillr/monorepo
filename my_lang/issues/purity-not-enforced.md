---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

LANG-003 is titled "Side effects stay where they are declared" and its why is "pure functions with side effects kept in input and output declarations", but nothing stops a `function` calling an `input` or `output`: `input r() { 5 } function main() { r() + 1 }` runs and prints `1`, and the user guide says so ("the compiler doesn't stop it yet"). The Accept line only checks `return` inside `input`, so the eval is green while the promise in the title isn't kept. This is a language design choice for Jim, so put it to him in the PR: either (a) make a call from a `function` to an `input` or `output` a codegen error (`main` would then be an `output` in programs that use them), with LANG-003's Accept line, a test and a transcript, or (b) narrow LANG-003's title and why to what it checks. Found by the [requirements-reality audit](../docs/audits/2026-11-29-small_products-requirements-reality.md).
