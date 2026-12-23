---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Scale page / Phase 3: read-only API"
order: 30
added: 2026-12-23
---

Serve the Scale page's data as `GET /api/v1/scale` on pane's read-only API ([pane decision 0003](../docs/decisions/0003-traffic-lights-and-read-only-api.md)): the snapshot's `scale` as JSON (levels, products, services, prices), so an agent writing a plan can read the suite's estimate without building the snapshot. GET and HEAD only, behind Access like every `/api/v1` route, listed by `GET /api/v1`, with a test that it round-trips the snapshot's `ScalePage`.
