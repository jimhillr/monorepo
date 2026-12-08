---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Private GitHub / Phase 4: runner seats behind one port"
order: 45
added: 2026-12-06
---

Build the Cloudflare Containers CI seat and leave it off ([plan](../docs/plans/2026-12-private-github.md), Jim 2026-12-06: "implement the cloudflare containers option as our second vendor, but not turn it on"). A Worker takes the gate's ready-change event, a Workflow starts a Container from the pinned jimhillr-ci image (forge decision 0006), runs mise run //:pr-ci with R2 caches, stores the log and built artifacts in R2 by SHA, and posts jimhillr/checks to whichever forge holds the change. Test it locally (wrangler dev with containers) and in unit tests; keep it out of every deploy task and add no Workers Paid plan, so it costs $0 until Jim turns it on from pane's CI seat switch. Write its cost (about $40 to $60 a month now, $200 at 5x) in forge/docs/cost.toml as off, and a short runbook for turning it on (Workers Paid, hard spending alert, first deploy, verify). Done when the local run posts a status for a test change and the seat is listed as off.
