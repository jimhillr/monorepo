---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

One cargo eval in `cookbook/evals.toml` matches no test, and `evals check` only warns (EVL-003), so its requirement reads as met without it. `manage-token-rules` (COOK-011) filters `each_broken_rule_is_refused`, which moved to `auth_sdk/token_check/src/token.rs`; its last result is from 2026-12-08, and COOK-011 still counts it. Either move `manage-token-rules` to an eval the cookbook's own test run reports (a cookbook test that calls the token check with a broken token) or drop it and say so. Done when `cargo run --manifest-path evals/Cargo.toml -- check` prints no EVL-003 for cookbook. See the [requirements-reality audit](../docs/audits/2026-12-23-cookbook-requirements-reality.md).
