---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "deploy / Phase 1"
order: 10
---

# Phase 1: zero-downtime merge checks (deploy zdd)

Jim, 2026-11-28: auto-rollback needs ZDD protections, with CI checks that migrations and schema changes are safe to roll back. Build `deploy zdd` (plan section 5.12): migration lint with sqlparser's SQLite dialect (expand vs contract), immutable migrations, the rollback test under Miniflare (N-1's tests against N's schema and data), golden fixtures from `docs/data-formats.toml`, client contract tests, and the `rollback-barrier` attention tag. Forge CI runs it as a required merge check for changes that touch a target with state. Start with `tofu_state`, the only D1 schema today. Conformance case 12.
