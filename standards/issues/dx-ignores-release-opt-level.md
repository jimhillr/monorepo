---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-30
---

Cookbook's and Bear Down's websites are not built the way their `Cargo.toml` says. dx 0.7 builds a website with a `wasm-release` profile of its own, which sets `opt-level = "s"` over the `opt-level` in `[profile.release]`. Cookbook's says "z" (smallest) and its README says the site is built with it. Bear Down's leaves `bear_down_core` at 3 (fastest), while its `[profile.release.package...]` lines for the rest should still hold.

In each project, set `[profile.wasm-release]` as `sparkhill/blue_eel/Cargo.toml` does, build the release before and after, compare the compressed wasm, and check the pages' speed. Keep the change only where it helps, and correct the README or comment either way. In Blue Eel it took about 40 KB off a first visit. An app that also uses `--wasm-split` needs Blue Eel's `src/low_numbers.rs` and `split_check` (`sparkhill/blue_eel_cloudflare`) with it; on 2026-12-30 only Blue Eel does. $0.
