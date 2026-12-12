---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel management app / Phase 3c: Experts page"
order: 35
added: 2026-12-12
---

Mount the shared People and access page from `auth_sdk/access_ui` ([access pattern phase 2](../../auth_sdk/issues/access-pattern-2-access-ui.md), build it first) in [the management app](../blue_eel_manage/README.md) as its Experts page, shown only with `appoint`, with its shared "no access" page and **Request access** button ([plan](../../auth_sdk/docs/plans/2026-12-request-access-button.md)) replacing today's page that shows the account ID, and `WaitingNotice` plus the count on the Experts tab for the admin. In [the Worker](../blue_eel_manage_worker/README.md), turn on `auth_sdk_authz`'s `levels` and `d1` features: load `../authz/levels.toml`, store appointments, requests and history in the `blue_eel` tenant of `jimhillr-products` (D1, decision 0021; create the database through `infra` if [user-feedback phase 2](../../issues/user-feedback-phase-2-tenant-store.md) hasn't), commit `access::Sql::new("blue_eel").migration()` as a D1 migration, add the access routes the pages call (`/api/access` and `/api/access/request`, with the verified email from [the email claim](../../auth_sdk/issues/access-ui-verified-email.md)), put `server::waiting` in `/api/me` for the admin, and merge the appointed experts with the admin's sealed grant in `access.rs` so `tune` covers both. Update the threat model, `docs/isolation.md` and `docs/cost.toml` for the D1 share. Design: [auth_sdk decision 0002](../../auth_sdk/docs/decisions/0002-one-admin-appoints-access-levels.md) items 4 and 5, [sparkhill decision 0002](../docs/decisions/0002-blue-eel-accounts-and-roles.md) items 3 and 10.
