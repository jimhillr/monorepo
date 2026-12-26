---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Each product stands on its own
order: 23
added: 2026-12-26
---

Make Bear Down read its host from [`docs/product.toml`](../docs/product.toml) ([product identity](../../standards/docs/product-identity.md)) instead of writing it out. [`docs/identity-baseline.toml`](../docs/identity-baseline.toml) lists what is left: 31 lines in 14 files on 2026-12-26. Rust code (`cli`, `live/src/fans.rs`, `web/src`) takes constants from a build script; `web/index.html`, `_headers`, both `mise.toml` files, `live/wrangler.toml` and `evals.toml` are generated from the file or held equal to it by a test. Do `live` in its own PR, because it redeploys the live scores Worker. Lower the baseline with `chores isolation --update-identity bear_down` in each PR. Nothing a person sees changes.
