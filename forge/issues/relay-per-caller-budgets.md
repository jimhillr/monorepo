---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 140
added: 2026-12-19
---

Today one stop on github.com halts every thread, so one looping caller can stop all of them. Give each caller (session id or agent key) an hourly budget and a per-minute burst cap for relayed git pushes and `/changes` calls, refuse past it with 429 and a `Retry-After`, and show spend per caller on secret management's status. Start with 60 `/changes` calls and 20 pushes an hour per caller. Why: [rate limit 2026-12-19](../docs/research/2026-12-github-app-rate-limit.md).
