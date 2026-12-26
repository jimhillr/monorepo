---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Each product stands on its own
order: 25
added: 2026-12-26
---

Make Cahokia read its host from [`docs/product.toml`](../docs/product.toml) ([product identity](../../standards/docs/product-identity.md)) instead of writing it out. [`docs/identity-baseline.toml`](../docs/identity-baseline.toml) lists what is left: 4 lines in 4 files on 2026-12-26. `web/src/main.rs` takes its origin from a build script; `cloudflare/mise.toml`, `playwright.config.ts` and `evals.toml` are held equal to the file by a test. Lower the baseline with `chores isolation --update-identity cahokia` in each PR. Nothing a person sees changes.
