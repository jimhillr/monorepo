---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-22
---

Add "Containers Write" to the test Cloudflare permission groups fixture in [tests.rs](../src/mint/tests.rs) (added to [secrets.toml](../docs/secrets.toml) on 2026-12-21 for Bear Down's odds Container). Currently 28 mint tests fail on main whenever infra CI runs. Done when `cargo test --manifest-path infra/Cargo.toml` passes.
