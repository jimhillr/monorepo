---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Merge gate roadmap / Phase 2: approve once, see the line"
order: 40
added: 2026-12-05
---

From the [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md) ("Seeing the line"). Post one commit status, `jimhillr/gate`, on each change's head saying where it is: waiting for approval, waiting for checks, ready and its place in line, landing, held and why, landed as a commit. Keep within the forge write budget (one status per state change, no comments on a normal landing). Add a queue page to pane fed by `GET /v1/coordinator`: the line, any pause or stop, each forge's main and health, and the last 20 landings with their wait.

Done when Jim can see from a PR's checks and from pane why an approved change hasn't landed.
