---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 2: a jimhillr.com host per Worker"
order: 30
added: 2026-12-12
---

Give the live scoreboard Worker `jimhillr-bear-down-live` its `bear-down-live.jimhillr.com` host once it is first deployed: add `worker_host("bear-down-live")` to the `jimhillr.com` zone in [zones.rs](../../infra/src/stacks/zones.rs) and claim the host as a surface in [docs/threat.toml](../docs/threat.toml) (SUB-006). It was left out of the hosts PR because the Worker is not deployed yet, and a custom domain for a Worker that does not exist fails the apply. Better still, deploy it with `workers_dev = false` from the start with the page fetching from the new host, so it never gets a `workers.dev` address ([plan](../../infra/docs/plans/2026-12-workers-dev-off.md)).
