---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Two cargo evals in `cookbook/evals.toml` match no test, and `evals check` only warns (EVL-003), so their requirements read as met without them. `recipe-day-links` (COOK-006) filters `test_adjacent_recipe_days`, but the test is `adjacent_recipe_days_wrap_round_the_year` in `core/src/calendar.rs`; it has never produced a result. `manage-token-rules` (COOK-011) filters `each_broken_rule_is_refused`, which moved to `auth_sdk/token_check/src/token.rs`; its last result is from 2026-12-08, and COOK-011 still counts it. Point `recipe-day-links` at the real test name, and either move `manage-token-rules` to an eval the cookbook's own test run reports (a cookbook test that calls the token check with a broken token) or drop it and say so. Done when `cargo run --manifest-path evals/Cargo.toml -- check` prints no EVL-003 for cookbook. See the [requirements-reality audit](../docs/audits/2026-12-23-cookbook-requirements-reality.md).
