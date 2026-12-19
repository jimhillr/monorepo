---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Replace the twelve hand-written calendar conversions (`days_from_civil`, `civil_from_days` and the like) with `chrono` (default features off on `wasm32`) or one shared library that wraps it (TIME-106), and add tests at 2038-01-19T03:14:08Z, 2106-02-07T06:28:16Z and 9999-12-31T23:59:59Z that round-trip (TIME-107). The copies: `chores/src/new_issue.rs`, `chores/src/forge/minutes/time.rs`, `royalty/cli/src/period.rs`, `bear_down/cli/src/main.rs`, `bear_down/live/src/time.rs`, `bear_down/core/src/kickoff.rs`, `forge/commit/src/lib.rs`, `pane/snapshot/src/time.rs`, `pane/web/src/view.rs`, `genai/model/src/pacing.rs`, `infra/src/mint/local.rs`, `design_system/health/src/time.rs`. All are `i64` today, so none is a 2038 bug; the point is one tested place. One PR per project is fine. Check each Worker's size budget after the switch. Decision: [0046](../standards/docs/decisions/0046-y2038-time-safety.md); findings: [Y2038 audit](../standards/docs/research/2026-12-y2038-audit.md).
