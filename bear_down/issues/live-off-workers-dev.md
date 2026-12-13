---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Real time / Phase 2: Live scores"
order: 24
added: 2026-12-13
---

Turn off the live Worker's `workers.dev` address once nothing reads it ([plan](../../infra/docs/plans/2026-12-workers-dev-off.md)): move `DEPLOY_URL` in `live/mise.toml`, the `live-scoreboard-answers` eval and the risk model's `live` surface to the Worker's `jimhillr.com` host (`bear-down-live.jimhillr.com`, or `api.bear-down.jimhillr.com` if the API host move, issue `live-scores-api-host`, has landed), then set `workers_dev = false` in `live/wrangler.toml`. Do it after the site pass (thread "Lock Bear Down live scores to the site") lands, keeping its `PASS_AUDIENCE` and `LEGACY_OPEN` vars, and not during a game window (Sunday, Monday or Thursday evening US time in season). Retire the `workers.dev` address in `standards/resources.toml` in the same PR (`needs-human`, AGENTS.md "Retire what you rename").
