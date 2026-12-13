---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Edge flags / Phase 3: flags API and flipping in pane"
order: 30
added: 2026-12-12
---

Store flag states behind each product's API, as the `flags` access category ([decision 0018 amendment of 2026-12-13](../docs/decisions/0018-feature-flags.md#amendment-flags-cost-nothing-when-unused-on-one-hosting-pattern-jim-2026-12-13) item 4; the category is point 2 of [cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)). For the jimhillr site: an API Worker answering `GET /v1/flags` (listed in the product's `docs/api.toml` with access `flags`), a `jimhillr-www-flags` Workers KV namespace in infra's cloudflare stack bound only to that Worker and read through `auth_sdk_edge_flags::kv::KvFlags` with a 60-second memory cache (the apply and credentials tokens need Workers KV Storage Write, a credential change for Jim), and a service binding from [jimhillr/www_worker](../../jimhillr/www_worker/wrangler.toml) to it in place of a KV binding, sending whether the visitor is a verified previewer. Then a page in pane, behind its Access sign-in, that lists each product's flags (key, description, state) and lets Jim set off, preview or on, writing the namespace and appending the change (who, when, before, after, why) to one file per product on a `flags` data branch, the way `claims` works (the 2026-12-12 amendment, item 4). Add a weekly check that each stored value matches the last history line, and the pane user guide section. Until this lands, a flag's state is its code default (`sponsor` defaults to `preview`). Needs phase 1b first.
