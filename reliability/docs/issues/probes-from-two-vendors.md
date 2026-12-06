---
kind: todo
priority: priority
tags: [agent-generated]
epic: "reliability / Phase 2: measure"
order: 10
added: 2026-11-29
---

With the operate domain: probe every deployed service's /livez and /readyz from each forge's CI schedule, dispatched by the gate coordinator like any other schedule, so uptime is measured from two vendors that don't host the service (REL-203). Store results as files and show each service's monthly uptime against its class target in pane. Cost $0 on public-repo minutes; check the GitLab minutes it would use before turning that side on.
