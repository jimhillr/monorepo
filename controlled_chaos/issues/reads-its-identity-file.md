---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Each product stands on its own
order: 26
added: 2026-12-26
---

Make Controlled Chaos read its host from [`docs/product.toml`](../docs/product.toml) ([product identity](../../standards/docs/product-identity.md)) instead of writing it out. [`docs/identity-baseline.toml`](../docs/identity-baseline.toml) lists what is left: 4 lines in 2 files on 2026-12-26. `mise.toml` and `evals.toml` are held equal to the file by a test. Lower the baseline with `chores isolation --update-identity controlled_chaos` in each PR. Nothing a person sees changes.
