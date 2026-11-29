---
added: 2026-11-29
kind: todo
priority: priority
tags: [agent-generated]
epic: "deploy / Status endpoints"
order: 20
---

# Status phase 2: the status crate for Workers

Decision 0002 point 5. A shared-plane library crate `status` (jimhillr_status) that routes /livez, /readyz, /startupz, /healthz and /infoz for workers-rs Workers, with registered checks (d1, secret, kv, analytics_engine, upstream), 30 s caching, a rate limit, and /infoz built from the DEPLOY_* vars plus an embedded Cargo.lock dependency list. Adopt it in telemetry, tofu_state, forge/merger and pane, and add audit rule DEP-001 (every Worker project depends on it).
