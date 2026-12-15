---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel one app / Phase 4: retire the management host"
order: 40
added: 2026-12-14
---

Once every role's pages are in Blue Eel ([phase 3](blue-eel-one-app-3-experts-and-admin.md)), retire the management app ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md) item 6): the Worker `jimhillr-blue-eel-manage` keeps its `/api/*` routes as Blue Eel's API Worker and drops its static assets and `blue_eel_manage/`; `manage.blue-eel.jimhillr.com` and the older first-level host retire in `standards/resources.toml` with Jim's approval (needs-human), and the API moves to the host [cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md) names. Update Blue Eel's Content Security Policy, `LEARNER_ORIGINS`, the Auth0 clients in `infra`, `docs/isolation.md`, the risk model and the user guides in the same PR.
