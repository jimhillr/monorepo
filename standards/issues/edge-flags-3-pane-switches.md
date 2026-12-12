---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Edge flags / Phase 3: flip flags in pane"
order: 30
added: 2026-12-12
---

Add a page to pane, behind its Access sign-in, that lists each site's edge flags (key, description, state) and lets Jim set off, preview or on, writing the site's KV namespace and appending the change (who, when, before, after, why) to one file per site on a `flags` data branch, the way `claims` works ([decision 0018 amendment](../docs/decisions/0018-feature-flags.md#amendment-edge-flags-for-unreleased-features-on-our-sites-jim-2026-12-12) item 4). Phase 1 left the KV namespace out, since nothing wrote it: add `jimhillr-www-flags` (and later each site's) as a `cloudflare_workers_kv_namespace` in infra's cloudflare stack (the apply and credentials tokens need Workers KV Storage Write, a credential change for Jim), bind it as `FLAGS` in [jimhillr/www_worker/wrangler.toml](../../jimhillr/www_worker/wrangler.toml), which reads it through `auth_sdk_edge_flags::kv::KvFlags` already, and bind it to pane. Add a weekly check that each KV value matches the last history line, and the pane user guide section. Until this lands, a flag's state is its code default in the site's Worker (`sponsor` defaults to `preview`). Needs phase 1 first.
