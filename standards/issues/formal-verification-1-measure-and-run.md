---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Formal verification / Phase 1: measure and run"
order: 10
added: 2026-12-19
---

Make the FV rules checkable ([formal-verification.md](../docs/formal-verification.md), [decision 0049](../docs/decisions/0049-formal-verification-with-kani.md)). Add `chores verify` with three subcommands: `--check` (audit) reads every `docs/verification.toml`, counts the non-test functions in each listed crate (skipping `#[cfg(test)]` modules and `verification.rs`) and the functions named on `/// Proves:` lines, and fails FV-001 (a harness in an unlisted crate, a listed crate with no `why`), FV-002 (a share under the crate's `floor`) and FV-004 (a `#[kani::proof]` without a `Proves:` line or a doc comment, a crate without the `kani` check-cfg); `--update` raises each `floor` to the whole percent the crate has reached, never lowers it; `run [--changed]` installs a pinned `kani-verifier` (cached), runs `cargo kani` per listed crate with a 2-minute time box per harness (FV-005) and fails on any failed proof. Wire `run --changed` into PR CI as its own job for projects with harnesses (CI-1xx budgets) and add a weekly workflow that runs every harness, with its `chores schedules` entry. Add a `verification` scorecard to pane (pane decision 0002): proven share per crate against its floor. FV-002 holds for `pay/core` only today (2 of 36); the rest is the phase 2 issue files in each project. Done when FV-001, FV-002, FV-004 and FV-006 show In force.
