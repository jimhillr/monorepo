---
kind: todo
priority: priority
tags: [agent-generated]
epic: "User feedback / Phase 7: QuickVote"
order: 73
added: 2026-12-23
---

**Due before 2027-03-20**, 90 days after the page first sent here (2026-12-24): the privacy page and the guide promise that what fans write is deleted after about 90 days, and nothing deletes it yet. Do the deletion first, on its own if the rest has to wait.

Step 3 of 3, after the form (landed 2026-12-24, [web/src/feedback.rs](../web/src/feedback.rs)): make the weekly per-arm summary from Bear Down's own D1 tables (`feedback` with `variant`, and `exposures`) instead of the shared telemetry Worker's export ([telemetry README](../../telemetry/README.md), [fan feedback plan](../docs/plans/2026-11-fan-feedback.md)). Only aggregates leave D1 (decision 0020 point 5): per arm, week and tab, the exposures and disagreements, as files in the repo. Before comparing arms, decide how to tell fans in the experiment from the rest: a fan who didn't agree to experiments always sees arm A (2026-12-24), so their feedback, and their exposures if they agreed only to measurement, count as arm A too. Run it as a deterministic job (our own binary, not an agent; Jim 2026-12-14), delete notes after about 90 days, put back the `observe` eval for BEAR-010 that at least one real disagreement arrived in the past two weeks in season (`fans-are-voting`, removed with the move because it read the telemetry dataset), read from D1, then take `bear_down` out of the telemetry Worker's accepted projects and its docs.
