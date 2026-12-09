---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Pass `--locked` to cargo build, clippy and test in the shared `ci` tasks in [standards/tasks](../tasks/README.md), so CI fails when `Cargo.lock` is out of date instead of silently resolving new versions, as Cargo Anvil does on every cargo call ([comparison](../docs/research/2026-12-cargo-anvil-compared.md)). Keep `fix` and `dev` unlocked so local work can still update the lock file.
