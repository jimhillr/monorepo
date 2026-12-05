---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Bogan first version / Phase 1: schema and listings"
order: 25
added: 2026-11-29
---

Finish making the evidence levels enforceable in `bogan/core` (phase 1). `bogan/core` already rejects a `documented` hop without `proof` and `checked = { by, on }`, a `verified` hop without `verified = { by, on, note }`, and a `declared` hop with either (`core/src/rules.rs`). Still open, each with a test: `by` must name someone in a curators list (`bogan/curators.toml`, Jim to start), since the [product brief](../docs/plans/2026-11-product-brief.md) example names the checker two ways (`by = "jim"` and `by = "curator"`); and Jim's 2026-11-28 answer that a seller's first listing needs its making hop at least documented (BOGN-005, the `bogn_005_` cargo eval), which needs a `listed` date on each listing so the build can tell which is first. `buy_url` is already https or mailto only (BOGN-006 allows an email address); decide whether curated domains need a list too. Found by the small_products actor: [audit report](../docs/audits/2026-11-29-small_products-requirements-reality.md).
