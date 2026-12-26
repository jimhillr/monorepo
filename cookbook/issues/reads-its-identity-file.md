---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Each product stands on its own
order: 24
added: 2026-12-26
---

Make Cookbook read its host from [`docs/product.toml`](../docs/product.toml) ([product identity](../../standards/docs/product-identity.md)) instead of writing it out. [`docs/identity-baseline.toml`](../docs/identity-baseline.toml) lists what is left: 11 lines in 9 files on 2026-12-26. Rust code (`web/src`, `manage/src/views.rs`) takes constants from a build script; `_headers`, `posthog.js`, `wrangler.toml`, `mise.toml` and `evals.toml` are held equal to the file by a test. Do it before [one-app-4](one-app-4-retire-management-app.md) moves the API's host. Lower the baseline with `chores isolation --update-identity cookbook` in each PR. Nothing a person sees changes.
