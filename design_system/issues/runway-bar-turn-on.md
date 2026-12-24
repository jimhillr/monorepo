---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Runway bar / Phase 8: turn it on"
order: 80
added: 2026-12-23
---

Turn the runway bar on once sponsorship is live ([decision 0004, amendment](../docs/decisions/0004-runway-bar-and-graceful-degradation.md#amendment-the-bar-is-behind-flags-jim-2026-12-23), DEG-111): when `sponsor/docs/project.toml` says `phase = "live"`, ask Jim which apps show it, set `BAR_ON` in `health/src/switch.rs` and those apps' own flags, and put the bar in their user guides. Blue Eel stays off unless Jim says otherwise. Each of those apps' APIs must answer `GET /v1/health` ([decision 0004, amendment](../docs/decisions/0004-runway-bar-and-graceful-degradation.md#amendment-the-data-comes-from-each-products-api-jim-2026-12-24)), or its bar is gray. On Blue Eel only signed-in people get an answer, so ask Jim whether signed-out visitors should see a gray bar or none.
