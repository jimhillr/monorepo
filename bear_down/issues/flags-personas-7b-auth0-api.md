---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Flags and personas / Phase 7: Bear Down"
order: 71
added: 2026-12-24
---

Let Bear Down's admin sign in. In infra's `auth0` stack, add a `ManagementApi` for `bear_down` with the identifier `https://api.bear-down.jimhillr.com/admin` (`AUTH0_AUDIENCE` in `live/wrangler.toml`), no Auth0 role or permission, and a `product_app` whose only origin is `https://bear-down.jimhillr.com`, as Blue Eel's is. It makes an Auth0 application, so its Infra Apply needs Jim's second approval (decision 0010); $0, inside Auth0 Free. Hand the live Worker the owner's email ([auth_sdk decision 0006](../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md) item 4; `live/src/staff.rs` already reads it): name `AUTHZ_BOOTSTRAP_ADMIN` in `WORKER_SECRETS` in `live/mise.toml`, and add `bear_down/live` to that secret's list in `.github/workflows/mise-projects.yml`. Infra Mint sets it once for every app ([runbook](../../standards/docs/runbooks/bootstrap-first-admin.md)). Add an e2e test under `wrangler dev` with `auth_sdk_token_check`'s test tenant: a stranger gets a 403, the first admin gets in, a second account doesn't, and the owner's new account gets in with **Become an admin** (`NoAccess`'s `owner_url`). Delete unanswered requests after 30 days in the daily sweep (`Access::prune_requests`): today only the admin opening the page does it. Then set `sign-in` in `docs/threat.toml`'s BEAR-T18 as live, and drop "nobody can sign in yet" from `docs/isolation.md` and `docs/cost.toml`.
