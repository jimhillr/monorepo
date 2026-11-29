---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Decision 0002 (MR !65, proposed) counts "three Workers that serve only code (telemetry, tofu_state, forge/merger)", and status phase 2 adopts the `status` crate in those three and pane. It misses `secrets/broker` (`jimhillr-secrets`), live since 2026-11-29, the fifth Worker. It also leaves the health routes already shipped: `GET /health` as plain `ok` (broker), `GET /health` as `{"status":"ok"}` (forge/merger) and `GET /api/health` (pane). Before !65 merges, add the broker to the context, point 5 and the phase 2 issue, and say that phase 2 replaces `/health` and `/api/health` with `/livez` (keeping each as an alias until the merger README, the broker README and `chores creds` stop naming it). Found by the [services audit](../../../standards/docs/audits/2026-11-29-services-pattern-drift.md#1-five-workers-three-health-shapes-four-copies-of-versionjson), finding 1.
