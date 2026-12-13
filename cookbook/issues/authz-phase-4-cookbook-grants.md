---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "One access pattern / Phase 4: Cookbook moves over"
order: 40
added: 2026-12-07
---

Move Cookbook's management access from the Auth0 `cookbook-manager` role to the shared access pattern ([auth_sdk decision 0002](../../auth_sdk/docs/decisions/0002-one-admin-appoints-access-levels.md), Migration, Cookbook): add `cookbook/authz/schema.zed` (`admin`, `curator`, `appoint`, `manage`, `view`), `examples.txt` and `levels.toml` (curator); seal Jim as the admin (`grants/admin/owner-1.sealed`) with a one-off workflow that reads his Auth0 `sub` (infra-credentials approval), so nobody types an ID; add the cookbook tenant's three access tables to `jimhillr-products`, its entry in `cookbook/docs/isolation.md`, and `jimhillr-products` in the nightly D1 export list of [reliability decision 0004](../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md) if it isn't there yet; the deploy writes `AUTHZ_RELATIONSHIPS` without printing it; `manage_worker` checks `manage` through `auth_sdk_authz` with the `levels` and `d1` features and fails closed; mount the shared "no access" page (with its **Request access** button and `/api/access/request` route) and People and access page, and the admin's `WaitingNotice`; add the one-time human task (with runbook) for Jim to approve his curator's request in the app. Once that is done, stop reading `manage:cookbook` and retire the `auth0-cookbook-managers` settings check and the [assign-cookbook-manager-role](../../standards/docs/runbooks/assign-cookbook-manager-role.md) runbook. Needs auth_sdk access-pattern phases 1 and 2 and a `cookbook-authz-key` declared in `infra/docs/secrets.toml` and handed to cookbook's deploys ([runbook](../../standards/docs/runbooks/authz-keys.md)). Replaces phase 4 of [auth_sdk decision 0001](../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md), which made each curator a sealed grant.
