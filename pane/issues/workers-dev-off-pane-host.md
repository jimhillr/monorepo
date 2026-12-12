---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 3: move holders to the new hosts"
order: 50
added: 2026-12-12
---

Move pane to `https://pane.jimhillr.com` once infra phase 2 lands: add the host to pane's Access app and its `/version.json` bypass in `infra/src/stacks/mod.rs` beside the old one (a credential change: `needs-human`, Jim approves), then `ACCESS_DOMAIN` and `DEPLOY_URL` in [mise.toml](../cloudflare/mise.toml), `deploy_url` in `pane/model/src/lib.rs`, the threat model, READMEs and user guide. [Plan](../../infra/docs/plans/2026-12-workers-dev-off.md).
