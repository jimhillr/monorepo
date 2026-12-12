---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 3: move holders to the new hosts"
order: 90
added: 2026-12-12
---

Move the merger and reviewer Workers to `forge-merger.jimhillr.com` and `forge-reviewer.jimhillr.com` once infra phase 2 lands, one at a time: `COORDINATOR` in `.github/workflows/gate-land.yml`, `DEPLOY_URL` in each `mise.toml`, the coordinator message in `merger/src/coord_glue.rs`, both READMEs, `forge/docs/threat.toml` and the `forge_merger` Access app in `infra/src/stacks/mod.rs` (both from PR [#1458](https://github.com/jimhillr/monorepo/pull/1458); the Access domain is an in-place update), the break-glass runbook, the gate and reviewer webhook runbooks and the `standards/settings.toml` entry, plus a human task for Jim to change each GitHub App's webhook URL. The old URL keeps answering until he reports it done, so the gate never stops. [Plan](../../infra/docs/plans/2026-12-workers-dev-off.md).
