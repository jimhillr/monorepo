---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Formal verification / Phase 1: measure and run"
order: 14
added: 2026-12-24
---

Add a `verification` scorecard to pane ([pane decision 0002](../../pane/docs/decisions/0002-scorecards.md)): the proven share of each risk-critical crate against its floor, from `chores verify --check` ([issue](formal-verification-1-measure-and-run.md)). The "Formal verification" light in [repo-health.toml](../repo-health.toml) only says whether the proofs we have still hold. Needs the scorecard format first ([issue](../../pane/issues/scorecard-format-and-check.md)).
