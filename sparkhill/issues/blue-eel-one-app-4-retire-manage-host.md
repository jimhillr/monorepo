---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel one app / Phase 4: retire the management host"
order: 40
added: 2026-12-14
---

Once every role's pages are in Blue Eel ([phase 3](blue-eel-one-app-3-experts-and-admin.md)), retire the management app ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md) item 6): the Worker `jimhillr-blue-eel-manage` keeps its `/api/*` routes as Blue Eel's API Worker and drops its static assets and `blue_eel_manage/`; `manage.blue-eel.jimhillr.com` and the older first-level host retire in `standards/resources.toml` with Jim's approval (needs-human), and the API moves to the host [cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md) names. Its endpoints are already listed, all `site-only`, in [docs/api.toml](../docs/api.toml) (2026-12-15). SUB-002 lets `api.blue-eel` serve only a Worker named `jimhillr-blue-eel-api`, so the move is: deploy the Worker under that name (the `cloudflare-deploy-sparkhill` token's `workers` list in `infra/docs/secrets.toml` changes, a credential change for Jim), add `nested_worker_host("api.blue-eel", "blue-eel-api")` in infra's `zones.rs` (its `hosts_follow_the_subdomain_standard` test still treats a nested `api` role as reserved under SUB-004; let it through for `<role>.<site>`, as SUB-002 says), move Blue Eel's calls (`learner_session.rs`, the experts' pages, `connect-src`) to it, set `workers_dev = false`, and retire `jimhillr-blue-eel-manage`, its hosts and its workers.dev surface in `standards/resources.toml` with Jim's approval.
