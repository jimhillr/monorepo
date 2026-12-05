---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Bogan first version / Phase 1: schema and listings"
order: 25
added: 2026-11-29
---

Make the evidence levels enforceable in `bogan/core`'s schema, as part of phase 1. The [product brief](../docs/plans/2026-11-product-brief.md) says only a curator sets `documented` or `verified`, but its schema lets any hop say `evidence = "verified"` with nothing behind it, and its own example names the checker two ways (`by = "jim"` and `by = "curator"`). Add rules with a test each: a `documented` hop needs `proof` and `checked = { by, on }`; a `verified` hop needs `verified = { by, on, note }`; `by` must name someone in a curators list (`bogan/curators.toml`, Jim to start); a `declared` hop has neither record. Also check Jim's 2026-11-28 answer that a seller's first listing needs its making hop at least documented, which needs a `listed` date on each listing so the build can tell which is first, and validate `buy_url` (https only, curated). These tests are the cargo evals for the matching phase 1 requirements. Found by the small_products actor: [audit report](../docs/audits/2026-11-29-small_products-requirements-reality.md).
