---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel management app / Phase 2: infra and Auth0"
order: 20
added: 2026-12-06
---

In `infra`: the Auth0 API `blue-eel-manage` (an audience only, no roles or permissions, per [sparkhill decision 0002](../docs/decisions/0002-blue-eel-accounts-and-roles.md)), the multi-factor Action for its audience and the app's single-page client (a credential change, Jim's second approval, decision 0010); the Worker `jimhillr-blue-eel-manage` in the cloudflare stack; the schema `sparkhill/authz/schema.zed` and Jim as the admin, a sealed grant (domain experts are then appointed in the app), and `sparkhill/authz/levels.toml` naming the `domain_expert` level ([auth_sdk decision 0002](../../auth_sdk/docs/decisions/0002-one-admin-appoints-access-levels.md)) (auth_sdk decision 0001, needs its phases 1 and 2); `standards/settings.toml` entries; `sparkhill/docs/isolation.md` for the shared Auth0 tenant and D1 tenant. The Worker uses the shared token check in [`auth_sdk/token_check`](../../auth_sdk/token_check/README.md). Design section 2 of the [plan](../docs/plans/2026-12-blue-eel-management-app.md).
