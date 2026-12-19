---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

The README's macOS install line sets `LLVM_SYS_180_PREFIX`, but the crate uses `llvm-sys` 181 and reads `LLVM_SYS_181_PREFIX` (as the user guide and `mise.toml` say), so a Mac user following the README gets "No suitable version of LLVM was found". Fix the README line. In the same pass, the README's "Lexer Features" lists string literals as supported and its usage example (`while let token = lexer.next_token()`) is an irrefutable pattern; point that section at [the user guide](../docs/user/README.md) for what the language does today, and keep the README to how the compiler is built. See the [audit report](../docs/audits/2026-12-05-small_products-user-docs.md).
