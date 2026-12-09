---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

For projects with `kind = "library"` in `docs/project.toml`, build docs in `mise run ci` with `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps`, so broken intra-doc links and malformed docs fail like a clippy warning, as Cargo Anvil's `doc-build` check does ([comparison](../docs/research/2026-12-cargo-anvil-compared.md)). Libraries are what other projects read the docs of (QUAL-305). Add it as a task in [standards/tasks](../tasks/README.md) that library projects include.
