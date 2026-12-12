---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel management app / Phase 3: app shell and letters"
order: 30
added: 2026-12-06
---

Build `sparkhill/blue_eel_manage` (Dioxus, Blue Eel's theme, `auth_sdk` sign-in) and `sparkhill/blue_eel_manage_worker` (static assets, `/api/*` only, the shared token check, then the `tune` and `appoint` permissions from the schema, with an Experts page for the admin in [sparkhill decision 0002](../docs/decisions/0002-blue-eel-accounts-and-roles.md); the Experts page is the shared People and access page from `auth_sdk/access_ui`, and the Worker uses `auth_sdk_authz` with its `levels` and `d1` features, as [auth_sdk decision 0002](../../auth_sdk/docs/decisions/0002-one-admin-appoints-access-levels.md) says, so needs its phases 1 and 2), with the Letters and Contact sheets pages drawn through `sparkhill_tracing` at each set's lettering version, the experts' user guide, evals, threat models and `docs/cost.toml`. Run the name check for "Blue Eel management app". Never link to GitHub. The Auth0 API `blue-eel-manage` (audience `https://jimhillr-blue-eel-manage.pages.dev/api`, no permission or role), the app's own single-page Auth0 application `blue-eel-manage` (sign-in only from `https://jimhillr-blue-eel-manage.jim-hill-r.workers.dev`) and multi-factor sign-in for that audience are in the `infra` auth0 stack; put the application's public client ID, from Infra Apply's output once Jim approves it, in the app as Cookbook's does. Wrangler creates the Worker `jimhillr-blue-eel-manage` on its first deploy, as for every Worker (the cloudflare stack manages no Worker scripts), so add its `wrangler.toml` with `workers_dev = true` and `preview_urls = false`, and update `sparkhill/docs/isolation.md` and `sparkhill/docs/cost.toml` in that PR. The admin's sealed grant is [phase 3b](blue-eel-manage-3b-owner-grant.md). Design sections 1, 3 and 4 of the [plan](../docs/plans/2026-12-blue-eel-management-app.md).
