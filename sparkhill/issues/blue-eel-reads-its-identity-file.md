---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Each product stands on its own"
order: 21
added: 2026-12-24
---

Make Blue Eel read its host and addresses from [`docs/product.toml`](../docs/product.toml) ([product identity](../../standards/docs/product-identity.md)) instead of writing them out. [`docs/identity-baseline.toml`](../docs/identity-baseline.toml) lists what is left: 35 lines in 19 files on 2026-12-24. Rust code (the app, the API Worker's mail and pages, `blue_eel_cloudflare/src/site.rs`) takes constants from a build script; `index.html`, `_headers`, both `mise.toml` files, `wrangler.toml` and `evals.toml` are generated from the file or held equal to it by a test. Split it by folder (`blue_eel`, `blue_eel_cloudflare`, `blue_eel_manage_worker`) so it doesn't collide with open Blue Eel PRs, and lower the baseline with `chores isolation --update-identity sparkhill` in each PR. Nothing a person sees changes.
