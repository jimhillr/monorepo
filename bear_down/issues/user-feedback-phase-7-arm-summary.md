---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 7: QuickVote"
order: 73
added: 2026-12-23
---

Step 3 of 3, after [the form](user-feedback-phase-7-form.md): make the weekly per-arm summary from Bear Down's own D1 tables (`feedback` with `variant`, and `exposures`) instead of the shared telemetry Worker's export ([telemetry README](../../telemetry/README.md), [fan feedback plan](../docs/plans/2026-11-fan-feedback.md)). Only aggregates leave D1 (decision 0020 point 5): per arm, week and tab, the exposures and disagreements, as files in the repo. Run it as a deterministic job (our own binary, not an agent; Jim 2026-12-14), delete notes after about 90 days, then take `bear_down` out of the telemetry Worker's accepted projects and its docs.
