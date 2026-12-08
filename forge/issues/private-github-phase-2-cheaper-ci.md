---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 2: cheaper CI"
order: 20
added: 2026-12-06
---

Cut PR CI from about 2,800 billable minutes a day ([plan](../docs/plans/2026-12-private-github.md)). Land decision 0006's CI speed phases (ci-speed-phase-1 to 4 issues) so every CI and CD step is a pinned prebuilt binary that runs on the smallest runner or a scratch image (plan, "Design principles for CI and CD", points 1 to 3), then: run trusted CI only when a change is out of draft and again only when its head changes (newer head cancels the older run); run only changed projects; Nightly CI only for projects changed since their last green run; Nightly coverage weekly. Done when a week of PR CI averages under 5 runner minutes a change, recorded in the minutes ledger.
