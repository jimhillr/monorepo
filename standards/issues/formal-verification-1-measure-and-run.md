---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Formal verification / Phase 1: measure and run"
order: 10
added: 2026-12-19
---

Hold each risk-critical crate to its floor ([formal-verification.md](../docs/formal-verification.md), [decision 0049](../docs/decisions/0049-formal-verification-with-kani.md)). `chores verify run`, the weekly workflow and its light on pane are done; the light says whether the proofs we have still hold, not how much is proven. Add to [`chores verify`](../../chores/src/verify/mod.rs): `--check` (audit) counts the non-test functions in each listed crate (skipping `#[cfg(test)]` modules and `verification.rs`) and the functions named on `/// Proves:` lines, and fails FV-001 (a listed crate with no `why`), FV-002 (a share under the crate's `floor`) and FV-004 (a `#[kani::proof]` without a `Proves:` line or a doc comment, a crate without the `kani` check-cfg); `--update` raises each `floor` to the whole percent the crate has reached, never lowers it. FV-002 holds for `pay/core` only (2 of 36, counted 2026-12-19), and the rest is the phase 2 issue files in each project, so FV-002 starts as a warning. Done when FV-001, FV-002 and FV-004 show In force.
