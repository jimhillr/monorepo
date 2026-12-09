---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Lint tests, examples and benches: change `cargo clippy -- -D warnings` to `cargo clippy --all-targets -- -D warnings` in every [standards/tasks](../tasks/README.md) file (`fix` already passes `--all-targets`), as Cargo Anvil does ([comparison](../docs/research/2026-12-cargo-anvil-compared.md)). Fix the new findings project by project or record them in each project's `docs/quality.toml` baseline so the change lands without a red run (QUAL-501, QUAL-507: new checks warn for a week first).
