---
kind: todo
priority: priority
tags: [agent-generated]
epic: "User feedback / Phase 7: QuickVote"
order: 73
added: 2026-12-23
---

Feedback is deleted 2 years after it was sent (the daily sweep, [live/src/fans.rs](../live/src/fans.rs)), but what fans sent from 2026-12-24 to 2026-12-27 goes after 90 days, from 2027-03-24, so a summary made later than that misses those days.

Step 3 of 3, after the form (landed 2026-12-24, [web/src/feedback.rs](../web/src/feedback.rs)): make the weekly per-arm summary from Bear Down's own D1 tables (`feedback` with `variant`, and `exposures`) instead of the shared telemetry Worker's export, retired 2026-12-29 ([telemetry README](../../telemetry/README.md), [fan feedback plan](../docs/plans/2026-11-fan-feedback.md)). Keep it in the same database, not in a Git branch (Jim, 2026-12-29): per arm and week, the exposures and disagreements. Only aggregates leave D1 (decision 0020 point 5). An exposure is a visit to Picks (`tab` is `picks`); rows from before 2026-12-29 count each ranking opened (`super_bowl`, `playoffs` or `nfc_north`), so don't add the two kinds. Before comparing arms, decide how to tell fans in the experiment from the rest: a fan who didn't agree to experiments always sees arm A (2026-12-24), so their feedback, and their exposures if they agreed only to measurement, count as arm A too. Run it as a deterministic job (our own binary, not an agent; Jim 2026-12-14), put back the `observe` eval for BEAR-010 that at least one real disagreement arrived in the past two weeks in season (`fans-are-voting`, removed with the move because it read the telemetry dataset), read from D1, then take `bear_down` out of the telemetry Worker's accepted projects and its docs.
