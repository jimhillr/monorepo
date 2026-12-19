---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Forge decision [0008](../docs/decisions/0008-reviewer-runner-and-private-github.md), resolution 2, chose "webhook-driven + fallback sweep on forge/merger's existing cron", so a missed webhook can't strand an eligible PR. `forge/reviewer` has the `POST /v1/sweep` route (`src/glue.rs`), but nothing calls it: `forge/merger` has no reference to the reviewer or `/v1/sweep`, and the reviewer has no cron (the account's three budgeted Cron Triggers are the merger's two and the gate's one). Before [reviewer-enable-live-approvals](reviewer-enable-live-approvals.md) turns approvals on, have one of the merger's existing crons call the sweep (with the bearer the reviewer's `auth.rs` expects, as a Worker secret or a service binding), with a test that the call is made at most once per cron tick. See the [audit report](../docs/audits/2026-12-05-operate-decision-drift.md).
