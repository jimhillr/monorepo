---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel one app / Phase 4: retire the management host"
order: 40
added: 2026-12-14
---

Retire the management app's host ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md) item 6). Every role's pages are in Blue Eel since 2026-12-15 (the experts' pages at `/experts`), `blue_eel_manage/` is gone, and the Worker `jimhillr-blue-eel-manage` serves only Blue Eel's API plus a page that sends the old address to `/experts`. Left, in one needs-human PR with Jim's approval: move the API to the host [cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md) names (`api.blue-eel.jimhillr.com`), with Blue Eel's `MANAGE_ORIGIN` and Content Security Policy following it; retire `manage.blue-eel.jimhillr.com`, the older first-level `blue-eel-manage.jimhillr.com` and the `blue-eel-manage` Auth0 application (its sign-in is no longer used) in `standards/resources.toml` and `infra`; and update `LEARNER_ORIGINS`, `docs/isolation.md`, `docs/threat.toml` and the user guides in the same PR.
