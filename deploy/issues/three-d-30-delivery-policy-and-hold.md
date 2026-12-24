---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 30
added: 2026-12-24
---

Phase 3 of [deploy decision 0004](../docs/decisions/0004-deploy-deliver-distribute.md), items 6 to 8. Add `<project>/docs/delivery.toml` (strategy, steps, bake_minutes, min_requests, checks) with the defaults by kind of target when a project has none, and `chores delivery` to check it in the audit (DLV rules in `deploy/AGENTS.md`: known strategy, steps rise to 100, `canary` refused for a target with static assets until the affinity question is settled). Build `hold`: the `deliver` task stops when the policy is `hold` or the landed PR carries the `hold-delivery` attention tag, and Jim delivers from pane through an approval like the ones secrets decision 0004 describes; agents never deliver a held version. Pane lists every held target and how long it has waited. Done when a held landing sits at 0% on a sandbox Worker, reachable only by override, until the button is pressed.
