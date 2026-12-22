---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Live scores site pass
order: 40
added: 2026-12-13
---

Point 9 of [cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md), now that the old open address is closed: redeploy [live/](../live/) as `jimhillr-bear-down-api` at `api.bear-down.jimhillr.com` (`nested_worker_host("api.bear-down", "bear-down-api")` in infra's `zones.rs`, SUB-002), with `PASS_AUDIENCE` and the page's URLs moved there, and its label added to the rate limited hosts in infra's `rate_limit.rs` (keep `bear-down-live` there until that host retires). The new Worker needs `BALLDONTLIE_API_KEY` again (a re-paste by Jim per [the runbook](../../standards/docs/runbooks/add-balldontlie-key.md), as a new human task) and its Turnstile secret from the deploy. Then retire `bear-down-live.jimhillr.com` and `jimhillr-bear-down-live` in [resources.toml](../../standards/resources.toml) (`needs-human`), and update the threat model, isolation guide and user guide. $0, about 1 session.

Jim (2026-12-22): go ahead with the move; he will re-paste `BALLDONTLIE_API_KEY` into the new Worker once, from the human task this work writes. Priority stays as set; start when a slot is free.
