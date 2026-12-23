---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "One app / Phase 4: retire the management app"
order: 40
added: 2026-12-23
---

Once a curator has signed in at `https://cookbook.jimhillr.com/curators` on the live site, retire the separate management app. Move `access.rs`, `library.rs`, `server.rs`, the library view and `manage.css` from `manage/` into `web/` and delete the `manage` crate. `manage_worker` stays as Cookbook's API Worker ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md) item 6) and serves no app: replace its static assets with a page that sends people to `/curators`, as Blue Eel did (`sparkhill/blue_eel_manage_worker/public`). Then move the API to `api.cookbook.jimhillr.com` ([cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)), change `SERVER` in `web/src/curators.rs` and the CSP with it, and retire the `cookbook-manage.jimhillr.com` and `workers.dev` hosts under the [resources rules](../../standards/docs/resources.md), with Jim's approval (`needs-human`). Update `docs/threat.toml`, `docs/isolation.md`, `docs/cost.toml`, `docs/roadmap.md` and the `manage-*` evals' addresses.
