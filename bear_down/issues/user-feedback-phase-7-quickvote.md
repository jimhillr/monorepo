---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 7: QuickVote"
order: 70
added: 2026-11-28
---

Bear Down no longer votes: since 2026-12-05 each game has "Disagree? Tell us why", an explicit-send form (`DisagreeBox` in `web/src/main.rs`, events in `web/src/feedback.rs`). Move that form onto the shared explicit-send feedback component in `feedback/dioxus` instead of a `QuickVote` (decision 0020 point 4), and move the feedback and exposures from the shared telemetry Worker to bear_down's own endpoint (feedback/worker) and its tenant tables, keeping the A/B arms, the weekly per-arm summary and the Playwright tests. If Blue Eel (phase 6) hasn't yet, add the FDBK-001, 002, 004 and 008 Playwright tests for the shared form here. See [the user feedback plan](../../standards/docs/plans/2026-11-user-feedback.md#what-already-exists-and-how-it-fits).
