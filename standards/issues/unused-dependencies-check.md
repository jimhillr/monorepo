---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Add an unused-dependency check, as Cargo Anvil runs `cargo-udeps` ([comparison](../docs/research/2026-12-cargo-anvil-compared.md)). Prefer `cargo-machete` (stable, no compile, seconds per project) over `cargo-udeps` (nightly, full build). Run it for affected Rust projects in the audit or `mise run ci`, warning first (QUAL-507), with an ignore list per project in its `Cargo.toml` metadata. Every unused dependency is compile time on each CI run and supply-chain surface for nothing. Pin the tool with the others ([one-tool-version-list](one-tool-version-list.md)).
