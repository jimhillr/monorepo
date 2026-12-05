---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

LANG-004's Accept line says "string literals compile to a pointer to a constant string", and the `ir-string-literal` eval (`test_string_literal_as_pointer`) plus `test_e2e_string_literal*` pin that behaviour, but [string-literal-compiles-to-a-pointer.md](string-literal-compiles-to-a-pointer.md) says codegen should refuse string literals until strings are supported. The requirement and the fix contradict each other, so whoever works the fix will turn an eval red. Do this in the same PR as that fix: drop the string clause from LANG-004, add "a string literal is an error until strings are supported" to LANG-002, and replace the three string tests with ones that expect the error. Found by the [requirements-reality audit](../docs/audits/2026-11-29-small_products-requirements-reality.md).
