---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Show the public surfaces inventory in pane. The job engine writes it to `reports/public-surfaces.json` in operate's private bucket ([public_surfaces.rs](../../operate/job_engine/src/public_surfaces.rs)): every public host, who claims it, its access, data and live state, every endpoint, the domains held, and what it found. Pane reads only its light from it. Serve that report (`pane_model::job_reports::READABLE`) and show it on the resources page: one row per host, grouped by project, with unclaimed hosts and live drift first. Jim, 2026-12-09: "create a process to have it run and be a part of our badges / dashboard."
