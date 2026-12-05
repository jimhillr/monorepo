---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Status endpoints / Phase 4: watchdog probing"
order: 40
added: 2026-12-03
---

Implement Phase 4 of [deploy decision 0002](../docs/decisions/0002-status-endpoints.md) (point 7). Have the operate watchdog ([operate decision 0002](../../operate/docs/decisions/0002-observability.md)) probe every deployed target's `/readyz` every 5 minutes and `/healthz` hourly, plus each third-party service listed in the target's `/infoz` under `dependencies.services`, and page through the incident path after two consecutive failures or one hour of `warn`. Uses 1 of the 3 budgeted cron triggers (~4,000 probes/day across 13 targets, under 2,000 Workers requests/day). Depends on Phase 2 and the observability project.
