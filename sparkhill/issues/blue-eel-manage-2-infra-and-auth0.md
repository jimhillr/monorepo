---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel management app / Phase 2: infra and Auth0"
order: 20
added: 2026-12-06
---

In `infra`: the Auth0 API `blue-eel-manage`, permission `manage:blue_eel`, role `blue-eel-expert`, its multi-factor Action and the app's single-page client (a credential change, Jim's second approval, decision 0010); the Worker `jimhillr-blue-eel-manage` in the cloudflare stack; the human task and runbook for Jim to give experts the role; `standards/settings.toml` entries; `sparkhill/docs/isolation.md` for the shared Auth0 tenant and D1 tenant. The Worker uses the shared token check in [`auth_sdk/token_check`](../../auth_sdk/token_check/README.md). Design section 2 of the [plan](../docs/plans/2026-12-blue-eel-management-app.md).

Waiting on Jim (2026-12-08): [auth_sdk decision 0001](../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md)
(proposed 2026-12-07, not yet approved) moves authorization out of Auth0
roles and permissions into a role schema and sealed grants in the repo.
If Jim approves it, this phase uses `sparkhill/authz/` grants and an
Auth0 API only as a token audience, with no `blue-eel-expert` role or
`manage:blue_eel` permission; if not, the plan's Auth0 role stands. Don't
build this phase until he decides.
