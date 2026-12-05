---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

The guide's Getting help names "No suitable version of LLVM was found" as the install failure, but the likelier one is different: on Ubuntu 24.04 with the `llvm-18` runtime installed and `llvm-18-dev` missing, `cargo install --path .` finds `llvm-config-18` and then fails deep in `llvm-sys`'s build with `error occurred in cc-rs: command did not execute successfully ... wrappers/target.c`, because the LLVM headers aren't there. Add that symptom and its fix (install `llvm-18-dev`) to Getting help in [docs/user/README.md](../docs/user/README.md), and say in Getting started that a fresh Debian or Ubuntu needs `sudo apt-get update` before the install line finds `llvm-18-dev`. Seen on 2026-12-05; see the [audit report](../docs/audits/2026-12-05-small_products-user-docs.md).
