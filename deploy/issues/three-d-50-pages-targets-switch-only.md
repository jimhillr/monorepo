---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 50
added: 2026-12-24
---

[deploy decision 0004](../docs/decisions/0004-deploy-deliver-distribute.md) item 8: a Pages site can't split traffic, so its only strategy is `switch` (upload as a preview deployment, check it, promote), which [the Pages promote test](../docs/issues/deploy-phase-0-pages-promote.md) has to prove first. List the 7 sites still on Pages with the to-do that moves each to Workers static assets (for example [www](../../jimhillr/issues/www-retire-pages-project.md) and [Blue Eel](../../sparkhill/issues/blue-eel-retire-pages-project.md)), add the missing ones as issue files in their own projects, and make `chores delivery` refuse `canary` or `hold` for a Pages target with a message naming that to-do. Done when every Pages site either has a move to-do or is gone.
