---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Flags and personas / Phase 6: www off /preview"
order: 60
added: 2026-12-14
---

Move www.jimhillr.com from the `/preview` Access path to [auth_sdk decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md): the jimhillr product's API Worker serves `GET /v1/flags` from its D1 (phase 1); a management app at `manage.www.jimhillr.com` (the shared access_ui shell, with Jim bootstrapped as admin by [auth_sdk decision 0006](../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md) item 4) sets the `sponsor` flag, `some` with Jim listed; [www_worker](../www_worker/README.md) uses the edge sign-in (phase 5, `auth_sdk_edge_flags::signin` and `edge`, see its README) instead of the Access cookie, with the public client ID of `auth0_client.www_edge` (infra's `auth0` stack, made by phase 5's apply) as a plain var and `audience` set to the jimhillr API's Auth0 API, which this phase declares. Then, with Jim's approval on a `needs-human` PR, retire the `www_preview` Access application in infra and `standards/resources.toml`, remove `/preview` handling and the `preview` state from `auth_sdk/edge_flags`, and delete [edge flags phase 3](../../standards/issues/edge-flags-3-pane-switches.md), which this replaces. Update the site's README and user guide. Needs auth_sdk phases 1, 2 and 5.
