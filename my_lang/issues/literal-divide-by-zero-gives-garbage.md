---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Dividing by a literal zero doesn't crash, it silently prints a wrong number: `function main() { 5 / 0 }` run with `my_lang run` printed `94350450418184` and exit 0 on 2026-12-05, because LLVM folds `sdiv 5, 0` to poison. Dividing by a variable that is zero crashes with SIGFPE, as the guide says, and [divide-by-zero-crashes](divide-by-zero-crashes.md) tracks that. When that issue adds the check before each division, make sure it also covers constant operands (check in codegen before folding, or refuse a literal zero divisor at compile time), and add a test for `5 / 0`. Until then, the guide's Getting help should say a division by zero can also give a meaningless number. See the [audit report](../docs/audits/2026-12-05-small_products-user-docs.md).
