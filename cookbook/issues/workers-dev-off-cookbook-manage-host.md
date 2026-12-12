---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 3: move holders to the new hosts"
order: 70
added: 2026-12-12
---

Move the cookbook management app to `https://cookbook-manage.jimhillr.com` once infra phase 2 lands: `DEPLOY_URL` in `manage_worker/mise.toml`, the eval and threat model URLs, and the user guide. When its Auth0 client lands ([issue](manage-auth0-spa-client.md)), its callbacks use only the new host. [Plan](../../infra/docs/plans/2026-12-workers-dev-off.md).
