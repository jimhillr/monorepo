---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 3: move holders to the new hosts"
order: 100
added: 2026-12-12
---

Move the secrets broker to `https://secrets.jimhillr.com` last, once infra phase 2 lands: `BROKER` in `chores/src/creds.rs`, the fallback origin in `broker/src/glue_sessions.rs`, `DEPLOY_URL`, the runbooks (`forge/docs/runbooks/jimhillr-environment.md`, `broker-browser-approval.md`, `standards/docs/runbooks/gemini-setup.md`) and the start-orchestrator skill, the `secrets_admin` Access app in `infra/src/stacks/mod.rs` (an in-place domain update, same AUD; it lands with PR [#1458](https://github.com/jimhillr/monorepo/pull/1458), else the hand-made app, [issue](admin-access-app-in-infra.md)), the threat model, plus a human task for Jim to change the Claude environment's network secret host and allowed hosts. Every session's forge tokens depend on that secret, so the old URL stays until Jim reports it done. [Plan](../../infra/docs/plans/2026-12-workers-dev-off.md).
