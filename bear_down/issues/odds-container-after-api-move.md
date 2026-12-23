---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Odds on events / Phase 7: Start on a final"
order: 73
added: 2026-12-22
---

Turn the odds Container back on for the live Worker on `api.bear-down.jimhillr.com`. Its first deploy (#1910, run https://github.com/jimhillr/monorepo/actions/runs/51173734756, 2026-12-22 21:53 UTC) shipped without its Container: `https://api.bear-down.jimhillr.com/infoz` says `"odds_seat":"off"`, which the `cloudflare-worker` deploy task sets when its Containers probe answers 401 or 403 (`CONTAINER_OFF_VARS` in `live/mise.toml`). Until it is back, odds are computed only by the game-day workflow, not on each final (decision 0019 point 7).

1. Read that run's deploy step: the warning names the HTTP status of the Containers probe. Agents can't read Actions from a cloud session, so ask Jim for the step's last lines if needed.
2. If the token lacks Containers Write, fix the scope in `infra/docs/secrets.toml` and have Infra Mint re-mint it (Jim approves). If it has it, find why the probe failed for the new Worker (a new application name, `jhr-cp-p1-pwrme9sc`, is made on first deploy).
3. Redeploy `bear_down/live` and check `/infoz` says `"odds_seat":"container"`.

$0. About 1 session.
