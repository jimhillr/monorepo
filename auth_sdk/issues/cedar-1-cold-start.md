---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Cedar engine / Phase 1: cold-start gate"
order: 10
added: 2026-12-09
---

In the spike (`auth_sdk/spikes/cedar_worker`), parse the Cedar schema and policies when the Worker starts (`#[event(start)]`) instead of on the first request, try Cedar's pre-parsed policy form, and measure: the startup wrangler reports on upload against PERF-702, and a cold request's CPU against the free 10 ms. If a cold request still goes over, record that phase 2 uses option 3 (a separate authorization Worker per app). Design: [auth_sdk decision 0003](../docs/decisions/0003-cedar-spike.md) items 5 and Migration.
