---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Admin in the app / Phase 2: Blue Eel's admin moves into the app"
order: 20
added: 2026-12-14
---

Move Blue Eel's admin from the sealed grant into the app, as [auth_sdk decision 0006](../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md) item 5 says. Phase 1 is done ([admins in the app](../../auth_sdk/authz/README.md#admins-in-the-app)). Add `Sql::admin_migration()` as a migration to `sparkhill/blue_eel_manage_worker/migrations/`; open the store with `Access::in_app` instead of `Access::new`, call `Access::seed_from_sealed`, put `server::admin_changes` in the "who am I" answer and mount `AdminChangesNotice`, so its first request after deploy seeds Jim's admin row from today's `AUTHZ_RELATIONSHIPS` secret (history reason `bootstrap`); confirm the row is live without a person (Jim, 2026-12-25: no manual testing), by a yes or no in the Worker's own status (an admin exists, never who), which the second PR waits for. There is no separate management host any more: the admin's pages are inside Blue Eel. Then, in a second PR in the same thread: delete `sparkhill/authz/grants/` and `recipient.pub`, drop `AUTHZ_PROJECT` from the Worker's `mise.toml` and the `SPARKHILL_AUTHZ_OPEN_KEY` line in `.github/workflows/mise-projects.yml`, and retire `sparkhill-authz-key` and the `AUTHZ_RELATIONSHIPS` Worker secret in `standards/resources.toml` (Jim's approval, `needs-human`). Update sparkhill decisions 0002 item 3 and 0006 (the admin is no longer a sealed grant; Blue Eel's admins must still be adults who accepted its agreement), `sparkhill/docs/isolation.md` and the manage Worker's README.
