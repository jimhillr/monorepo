---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Power of 10 / Phase 2: clippy lints"
order: 20
added: 2026-12-12
---

After [code quality phase 1](../../issues/code-quality-phase-1-baselines-and-ci.md) wires `chores quality --check` into the hooks and PR CI, add the clippy lints that [power-of-ten.md](../docs/power-of-ten.md) names for phase 2 to the strict profile in [profile.toml](../quality/profile.toml): `clippy::infinite_loop` (P10-2), `clippy::rc_buffer` and `clippy::mem_forget` (P10-3), `clippy::debug_assert_with_mut_call` and `clippy::missing_assert_message` (P10-5), `clippy::shadow_unrelated` (P10-6), `clippy::let_underscore_must_use` and `clippy::unused_result_ok` (P10-7). Add `disallowed-methods` for `Box::leak`, `Vec::leak` and `String::leak` to [clippy.toml](../quality/clippy.toml) with a reason naming P10-3, and copy it into cahokia's `clippy.toml`. Run `chores quality --update --accept-rise` for every project in the same PR and say in the PR how much each baseline rose. Each new lint warns for a week first (QUAL-507). [Decision 0042](../docs/decisions/0042-power-of-ten.md).
