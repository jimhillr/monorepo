---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

A function that calls itself crashes the compiler process: `function main() { main() }` under `my_lang run` prints "thread 'main' has overflowed its stack" and aborts with status 134. my_lang has no `if` yet, so every recursive call is infinite. Since a function can only call functions defined before it, the only possible recursion today is a function calling itself (directly, by its own name). Until conditionals exist, make that a codegen error ("'main' calls itself, and with no 'if' it would never stop"), with a test and a `tests/cmd/LANG-002-*` transcript, as LANG-002 asks ("never a crash"). Mention it under "How to write functions" in `docs/user/README.md`. Found by the [requirements-reality audit](../docs/audits/2026-11-29-small_products-requirements-reality.md).
