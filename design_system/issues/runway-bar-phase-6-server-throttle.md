---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Runway bar / Phase 6: server throttles"
order: 60
added: 2026-12-13
---

Server side of graceful degradation for product APIs on `api.<product>.jimhillr.com` (cost 0005): every answer carries `x-jimhillr-health` with the capacity level (or Jim's manual one), never the money level, because the bar reads `critical` there as "may stop soon", and an API on another origin than its app lists it in `Access-Control-Expose-Headers`; in shed mode `optional` routes answer 503 and `standard` routes are rate-limited per route, per signed-in account or per site pass (never per IP, never by sponsorship; paid x402 calls skip it), with `Retry-After` and the shared body; `essential` routes are never touched. The level comes from an hourly snapshot in the product's own KV namespace, cached 60 seconds per isolate; declare the snapshot job's KV write scope under IAM for Jim's approval in pane before it runs. First confirm whether Cloudflare bills the Workers rate-limit binding; if it does, use a per-isolate token bucket instead. Add a local `wrangler dev` test that essentials answer 200 in shed mode (never load anything Cloudflare runs). Needs phase 1 and the product API hosts. [Decision 0004](../docs/decisions/0004-runway-bar-and-graceful-degradation.md) points 5 to 8, [plan](../docs/plans/2026-12-runway-bar-and-degradation.md).
