---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel management app / Phase 3: app shell and letters"
order: 30
added: 2026-12-06
---

Build `sparkhill/blue_eel_manage` (Dioxus, Blue Eel's theme, `auth_sdk` sign-in) and `sparkhill/blue_eel_manage_worker` (static assets, `/api/*` only, the shared token check needing `manage:blue_eel`), with the Letters and Contact sheets pages drawn through `sparkhill_tracing` at each set's lettering version, the experts' user guide, evals, threat models and `docs/cost.toml`. Run the name check for "Blue Eel management app". Never link to GitHub. Needs [blue-eel-manage-2-infra-and-auth0](blue-eel-manage-2-infra-and-auth0.md). Design sections 1, 3 and 4 of the [plan](../docs/plans/2026-12-blue-eel-management-app.md).

Waiting on Jim (2026-12-08): [auth_sdk decision 0001](../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md)
(proposed 2026-12-07, not yet approved) moves authorization out of Auth0
roles and permissions into a role schema and sealed grants in the repo.
If Jim approves it, this phase uses `sparkhill/authz/` grants and an
Auth0 API only as a token audience, with no `blue-eel-expert` role or
`manage:blue_eel` permission; if not, the plan's Auth0 role stands. Don't
build this phase until he decides.
