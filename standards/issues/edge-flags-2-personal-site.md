---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Edge flags / Phase 2: the personal site"
order: 20
added: 2026-12-12
---

Move `me` (Jim's personal site) from Cloudflare Pages to Workers static assets, once and for good ([decision 0018 amendment of 2026-12-13](../docs/decisions/0018-feature-flags.md#amendment-flags-cost-nothing-when-unused-on-one-hosting-pattern-jim-2026-12-13) item 1): the shared `cloudflare-worker-assets` tasks, the sponsor parts marked `data-flag="sponsor"` instead of the build-time `Features` switch in me/src/lib.rs, the edge Worker's script and `/preview` Access application only while the prerender's `flags.json` lists a flagged page (so the site is assets-only, with zero Worker requests, once the flag is deleted), and the Pages project retired with Jim's approval. Needs phase 1b first.
