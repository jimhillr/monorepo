---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Admin in the app / Phase 1: admin as an in-app level"
order: 10
added: 2026-12-14
---

Make `admin` a level stored in the app, as [decision 0006](../docs/decisions/0006-admin-is-an-in-app-role.md) items 1 to 4 and 6 say. In `auth_sdk/authz/src/access/`: the library adds `admin` to every app's levels (never in `levels.toml`); `Access::check` and `is_admin` read admin rows from the store instead of the sealed `AUTHZ_RELATIONSHIPS` relationships, failing closed on a store error; only an admin can appoint, change or remove an admin, and only someone already holding a level or with a waiting request; a new `AccessError::LastAdmin` refuses removing or demoting the last admin; a bootstrap path that, only while there are zero admin rows, makes a sign-in whose verified email matches the `AUTHZ_BOOTSTRAP_ADMIN` Worker secret (management audience, `email_verified` true) the first admin with a history row reason `bootstrap`, in one batch; and, for Blue Eel's move (phase 2), the same seeding from the opened `AUTHZ_RELATIONSHIPS` admin when present. Add to `Sql::migration` the `BEFORE DELETE` and `BEFORE UPDATE` triggers on `<tenant>_appointments` that abort any change leaving no `admin` row, with tests that a raw query can't drop the last admin. In `auth_sdk/access_ui`: admins listed as a level, a Make admin action with a confirm naming the person by email, a notice to every admin for each admin change, a hint to add a second admin while there is one, and no remove or demote for the last admin. Add the bootstrap `workflow_dispatch` job in `infra-credentials` (until secret management ships, secrets decision 0004) and its runbook, the break-glass runbook in `auth_sdk/docs/runbooks/` (item 7) linked from the reliability DR plan, and the deploy step that deletes `AUTHZ_BOOTSTRAP_ADMIN` once an admin exists. Update the access_ui threat model, evals and admin user guide.
