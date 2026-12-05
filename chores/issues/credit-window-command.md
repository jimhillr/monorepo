---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Baked skills / Phase 2: more commands"
order: 10
added: 2026-11-27
---

Add `chores credit-pace`: given the newest `rate_limit_event`s (JSON from the session API) and the count of working threads, apply the weekly pacing rule in [genai decision 0001](../../genai/docs/decisions/0001-weekly-credit-pacing.md) (stop, five-hour hard stop, pace line, ahead, per-thread cost, behind) and print how many threads to start and the numbers behind it, with unit tests for each branch. Then wire it into [the scheduled task prompt](../../standards/docs/scheduled-tasks/weekly-credit-pacer.md) only if the hourly run can call it cheaply (today a run clones nothing, and a cold `cargo build` of `chores` would cost more than the arithmetic it replaces). See the [baked skills plan](../docs/plans/2026-11-baked-skills.md).
