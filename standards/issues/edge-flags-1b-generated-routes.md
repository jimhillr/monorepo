---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Edge flags / Phase 1b: run code only on flagged pages"
order: 16
added: 2026-12-13
---

Make the build decide which paths run the edge Worker ([decision 0018 amendment of 2026-12-13](../docs/decisions/0018-feature-flags.md#amendment-flags-cost-nothing-when-unused-on-one-hosting-pattern-jim-2026-12-13) items 1 to 3). The `edge_flags` prerender step in [auth_sdk/edge_flags](../../auth_sdk/edge_flags/README.md) writes `flags.json` beside the site's output (each page path and the flag keys marked on it with `data-flag`). The shared [cloudflare-worker-assets](../tasks/cloudflare-worker-assets.toml) deploy generates `run_worker_first` from it (each flagged page and its `index.html` twin, plus the site's sign-in paths `/signin`, `/auth/callback` and `/signout` while any flag is declared ([auth_sdk decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md) item 3); one glob per folder past Cloudflare's 100 patterns) and deploys assets-only, without `main`, when the manifest is empty. A check fails the build when a flagged page isn't covered. Replace the hand-written list in [jimhillr/www_worker/wrangler.toml](../../jimhillr/www_worker/wrangler.toml), add a test that a site with no flags deploys with no script, and say in [standards/docs/free-tiers.md](../docs/free-tiers.md) that site Workers never turn on Workers Cache (it bills asset requests).
