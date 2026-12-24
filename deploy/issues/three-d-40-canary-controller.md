---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 40
added: 2026-12-24
---

Phase 4 of [deploy decision 0004](../docs/decisions/0004-deploy-deliver-distribute.md), items 9, 10 and 12. Depends on the deploy service holding leases ([phase 2 of decision 0001](../docs/issues/deploy-phase-2-service-live.md)); it replaces [gradual Workers deploys](../docs/issues/deploy-phase-3-gradual-and-barriers.md), whose barrier rules it keeps. In the per-target Durable Object, run a delivery as a state machine on alarms: set the share for a step, bake, run the checks (smoke evals by override, status endpoints, and the error rate only when both versions served `min_requests`), then step on or shift back, pin and page Jim. Never auto-shift back across a rollback barrier. Each transition is an event on the event hub. Add conformance cases: a step that fails its smoke check shifts back; too few requests skips the error-rate check and says so in the record; a lost alarm resumes at the same step. Done when Bear Down's live Worker delivers 10%, 50%, 100% on its own and a seeded bad version never passes 10%.
