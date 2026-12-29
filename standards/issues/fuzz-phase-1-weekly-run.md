---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Fuzz testing / Phase 1: first target and weekly run"
order: 10
added: 2026-12-09
---

Start fuzzing ([fuzzing.md](../docs/fuzzing.md), [decision 0041](../docs/decisions/0041-fuzz-testing.md)). Jim approved decision 0041 and NCSA for fuzz crates on 2026-12-09. Allow NCSA for fuzz crates only, not in [licenses.toml](../licenses.toml), which would allow it everywhere: teach LIC-007 ([licenses.md](../docs/licenses.md)) that a crate in a `fuzz/` folder that no other crate depends on isn't something we ship; add `auth_sdk/authz/fuzz/` (own `[workspace]`, dated nightly in `rust-toolchain.toml`) with targets for `Schema::parse`, `grants::GrantPath::parse` and `seal::check_sealed`, each checking a property (FUZZ-002); add `chores fuzz run` (finds `fuzz/` crates, time-boxes each target, least recently fuzzed first, 60 fuzzing minutes a week in total) and `.github/workflows/fuzz-weekly.yml` that calls it on Sundays with every job under 30 minutes (CI-103), plus its entry for `chores schedules`. Upload any failing input as an artifact and fail the run red; never touch PR CI. Make sure the coverage, quality and license audits skip or handle `fuzz/` crates. Done when FUZZ-004 is In force.
