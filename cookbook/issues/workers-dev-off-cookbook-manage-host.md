---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 3: move holders to the new hosts"
order: 70
added: 2026-12-12
---

Move the cookbook management app to `https://manage.cookbook.jimhillr.com` ([sparkhill decision 0003](../../sparkhill/docs/decisions/0003-management-app-host.md), the same shape for every management app) once [infra/issues/nested-manage-hosts.md](../../infra/issues/nested-manage-hosts.md) lands: `DEPLOY_URL` in `manage_worker/mise.toml`, the eval and threat model URLs, and the user guide. Its Auth0 client ([issue](manage-auth0-spa-client.md)) then moves too: change `.served_at(...)` on cookbook's entry in `management_apis()` in `infra/src/stacks/mod.rs` to the new host only, a credential change. [Plan](../../infra/docs/plans/2026-12-workers-dev-off.md).
