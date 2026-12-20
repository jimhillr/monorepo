---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-15
---

Give Blue Eel's learner routes (`/api/learner/grants`, `/api/learner/tracings`) the Turnstile site pass of [cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md) point 3 before `LEARNER_SHARING` is switched on: an invisible Turnstile widget on blue-eel.jimhillr.com (minted like Bear Down's, PR 1563), `POST /v1/pass` on the API Worker, and the learner routes refusing a call without a valid pass with `403 site_only`. Today they check only a learner's key and the browser's origin, which any script can send, so the per-key and per-IP limits (SPK-T9) are the only guard. The signed-in routes already carry the sign-in pass (point 10): an Auth0 token for Blue Eel's API. Update [docs/api.toml](../docs/api.toml) notes and the risk model in the same PR. $0 (Turnstile is free), about 1 to 2 sessions.
