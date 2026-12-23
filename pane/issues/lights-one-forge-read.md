---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Traffic lights and read-only API / Phase 3: scale"
order: 10
added: 2026-12-22
---

Build the lights from one paged read instead of one forge call per workflow: `GET /repos/<repo>/actions/runs?branch=main&status=completed&exclude_pull_requests=true&per_page=100`, keeping the newest run per workflow path, and stop paging once every workflow in `repo-health.toml` has a run or after 3 pages (the rest grey "no recent run"). Needed before about 1,000 workflows, the Workers subrequest limit ([pane decision 0003](../docs/decisions/0003-traffic-lights-and-read-only-api.md), Cost at scale, 100x). Skip it if most checks read scorecards by then.
