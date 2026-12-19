---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Side-effect guards / Phase 2: dependency effect allow-lists"
order: 20
added: 2026-12-19
---

Layer 2 of the [side-effect guards plan](../docs/plans/2026-12-side-effect-guards.md#layer-2-each-dependency-may-use-only-what-it-used-before-cackle): pin cargo-acl (Cackle) 0.9.0 in mise, commit a cackle.toml beside each Cargo.lock (start with `--auto-accept-fixes`, then review), run `cargo acl --no-ui` in the hooks and PR CI for the lockfiles a change touches and nightly for all, on GitHub only. Add cackle.toml to the security files the Security summary watches. Warnings for two weeks, then errors.
