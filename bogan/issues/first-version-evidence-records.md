---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Bogan first version / Phase 1: schema and listings"
order: 25
added: 2026-11-29
---

Finish the evidence rules in `bogan/core` (phase 1). `bogan/core` already requires `proof` and `checked = { by, on }` on a `documented` hop and `verified = { by, on, note }` on a `verified` one (BOGN-003), but any `by` passes, so a seller could still write their own name. Add rules with a test each: `by` must name someone in a curators list (`bogan/curators.toml`, Jim to start); a `declared` hop has neither record. Also check Jim's 2026-11-28 answer that a seller's first listing needs its making hop at least documented, which needs a `listed` date on each listing so the build can tell which is first, and validate `buy_url` (https only, curated). These tests are the cargo evals for the matching phase 1 requirements. Found by the small_products actor: [audit report](../docs/audits/2026-11-29-small_products-requirements-reality.md).
