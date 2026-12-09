---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "One access pattern / Phase 6: flags app managers as a level"
order: 60
added: 2026-12-09
---

When the flags Worker of [decision 0018](../standards/docs/decisions/0018-feature-flags.md) is built: each app with modes adds an app manager level (`relation app_manager: user`, `permission set_modes = app_manager + admin`) to its schema and `levels.toml`, and `/v1/manage/*` checks `set_modes` through the app's management Worker instead of an Auth0 `manage:{app}` permission. Amend decision 0018 items 3 and 6 to say so. Design: [auth_sdk decision 0002](../auth_sdk/docs/decisions/0002-one-admin-appoints-access-levels.md) item 8.
