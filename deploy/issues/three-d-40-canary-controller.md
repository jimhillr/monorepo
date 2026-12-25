---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 40
added: 2026-12-24
---

Phase 4 of [deploy decision 0004](../docs/decisions/0004-deploy-deliver-distribute.md), items 9, 10 and 12, as amended by [decision 0005](../docs/decisions/0005-safe-to-deliver.md) items 6, 10 and 11. Depends on the deploy service holding leases ([phase 2 of decision 0001](../docs/issues/deploy-phase-2-service-live.md)); it replaces [gradual Workers deploys](../docs/issues/deploy-phase-3-gradual-and-barriers.md), whose barrier rules it keeps. In the per-target Durable Object, run a delivery as a state machine on alarms: gather the evidence the policy names at 0% (by override), then set the share for a step, wait until both versions answered `step_requests` real requests (read from the [answer counts per version](../../telemetry/issues/answer-counts-per-version.md)), compare error rates, then step on or shift back, pin and page Jim; when a step has not reached its count in `step_max_minutes`, finish as a switch and record "too little traffic for a canary". After delivery keep the previous version at 0% and keep watching until the new one answered `watch_requests` real requests. Never auto-shift back across a rollback barrier. Each transition is an event on the event hub. Add conformance cases: a step that fails its smoke check shifts back; too few requests finishes as a switch and says so in the record; worse signals during the watch shift back; a lost alarm resumes at the same step; a newer landing replaces a candidate whose checks have not started, waits behind one whose checks are running or whose delivery is part way (a landing every minute for an hour must still deliver at least once per run of checks) and never waits for a watch (decision 0005 items 17 and 18); a landing with no run of its own is still delivered (item 19). Done when Bear Down's live Worker delivers 10%, 50%, 100% on its own and a seeded bad version never passes 10%.
