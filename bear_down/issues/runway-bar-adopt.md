---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Runway bar / Phase 7: first adopters"
order: 70
added: 2026-12-13
---

Put `RunwayBar` at the top of Bear Down's header (`web/src/main.rs`) behind its own flag, off (`app_on`, DEG-111; Jim, 2026-12-23), add `GET /v1/health` to its API behind the site pass, as `site-only` in `docs/api.toml` (copy Blue Eel's `src/health.rs`; the `HEALTH_REPORT` step in `standards/tasks/cloudflare-worker-assets.toml` also has to go into `cloudflare-worker.toml`, which its Worker deploys with), pass each live-scores answer to `note_answer`, write `docs/degradation.toml` (live-score polling is `optional`: every 2 minutes instead of 15 seconds in conserve mode, and no push socket ([live-push-turn-on](live-push-turn-on.md)), last scores only in shed mode; recommendations `standard`; the money page and sign-in `essential`), and make the live-scores client back off on `Retry-After` and show the shared notice. Before and after screenshots in the PR. The bar and its data are built (runway bar phases 3 and 4, 2026-12-24). The live Worker declares the `runway_bar` flag since 2026-12-25 (`authz/flags.toml`), so everything but the preview for chosen people can be built now; the preview needs [the admin's page](flags-personas-7c-admin-page.md). [Decision](../../design_system/docs/decisions/0004-runway-bar-and-graceful-degradation.md), [plan](../../design_system/docs/plans/2026-12-runway-bar-and-degradation.md).
