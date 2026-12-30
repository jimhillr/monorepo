---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Admin in the app / Phase 2: Blue Eel's admin moves into the app"
order: 20
added: 2026-12-14
---

Remove what made Blue Eel's first admin, now that the admin is a person in the app ([auth_sdk decision 0006](../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md) item 5). The first pull request landed the move: its Worker makes Jim's row from the `AUTHZ_RELATIONSHIPS` secret on the first request, and its `/readyz` says `live` only once an admin exists.

Before starting, check that <https://api.blue-eel.jimhillr.com/readyz> says `live` for a build with `migrations/0037_blue_eel_admin_in_app.sql`. Then, in one pull request that Jim approves because it retires a credential:

- Delete `sparkhill/authz/grants/` and `sparkhill/authz/recipient.pub`, `AUTHZ_PROJECT` in the manage Worker's `mise.toml`, and `SPARKHILL_AUTHZ_OPEN_KEY` in `.github/workflows/mise-projects.yml`.
- Retire `sparkhill-authz-key` and the `AUTHZ_RELATIONSHIPS` Worker secret in `standards/resources.toml` and [threat.toml](../docs/threat.toml), and delete the secret from the Worker.
- Delete `access::seed` and the code in `src/lib.rs` that calls it. The tests and the end-to-end runs insert the admin's row instead.
- Give the owner the way back in that Bear Down has: `/api/access/owner` with `AUTHZ_IN_APP_ADMINS = "1"` in the Worker's `mise.toml`, which gives the Worker the `AUTHZ_BOOTSTRAP_ADMIN` secret ([admins in the app](../../auth_sdk/authz/README.md#admins-in-the-app)). Until then, only the break-glass migration helps if the only admin can't sign in.
- Ask an admin to accept the expert agreement again when it changes, as an expert is. Today `asks::agreed` says yes for every admin, so one who accepted an older version is not asked.
