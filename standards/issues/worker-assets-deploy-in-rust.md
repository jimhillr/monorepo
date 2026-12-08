---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Port the `deploy` script in [cloudflare-worker-assets.toml](../tasks/cloudflare-worker-assets.toml) (write `version.json`, build the `DEPLOY_*` vars, look up the Access AUD, run `wrangler deploy`) into a `chores` command, so it no longer depends on a shell and gets unit tests (QUAL-404). [PR 1247](https://github.com/jimhillr/monorepo/pull/1247) added bash arrays and a here-string to it while mise ran it with `sh`, and every deploy of pane, sponsor and cookbook's manage_worker failed from 2026-12-06 until the task was given `shell = "bash -c"` ([failed run](https://github.com/jimhillr/monorepo/actions/runs/47989973771)). Until it is ported, a PR check that runs `bash -n` (or `sh -n` for tasks without a `shell`) over every shared task script in `standards/tasks/` would have caught it before it landed.
