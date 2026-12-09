---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Show the public surfaces inventory in pane. The weekly [All Public Surfaces](../../.github/workflows/all-public-surfaces.yml) run writes `surfaces.json` (every public host, who claims it, its access, data and live state, every endpoint, and the findings), and its badge already shows on the Health page through [repo-health.toml](../../standards/repo-health.toml), which links to `/resources`. Have the snapshot build the same inventory from the repo (`threat_model::inventory`, as the resources page builds the declared side), merge the run's live side when given, and show it on the resources page: one row per host, grouped by project, with unclaimed hosts and live drift first. Jim, 2026-12-09: "create a process to have it run and be a part of our badges / dashboard."
