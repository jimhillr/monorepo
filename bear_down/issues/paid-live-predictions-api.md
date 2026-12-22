---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Paid live API
order: 90
added: 2026-12-05
---

Move Bear Down's prediction and reason data into an API with a backend that updates live as game scores arrive, charged by HTTP 402 (Jim, 2026-12-05; [roadmap](../docs/roadmap.md#later-a-paid-live-predictions-api)). The free site's own live scores and fast guide updates are separate work that does not wait for this ([decision 0015](../docs/decisions/0015-live-data-apart-from-the-simulation.md)), and this API must never resell a score from an unlicensed source: under [cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md) it may sell our own predictions as a `monetized` endpoint but never carry a BALLDONTLIE score, whose terms forbid a substitute feed paid or free. Don't start until every gate holds: x402 works end to end (revenue phases 4 and 5 in cost/docs/plans/2026-11-revenue-402.md), the API's revenue covers its running cost, and the nflverse and live-score sources allow serving their data this way. When it starts, first write a plan with a decision record superseding decision 0001 (static site rebuilt nightly): the backend: the odds endpoints of [decision 0019](../docs/decisions/0019-odds-computed-on-events-served-by-the-api.md) (points 4, 5 and 8), which already serve every computation from D1 to our own site, move from `site-only` to `monetized` with a price, their own `pay_to` and a voluntary nflverse share; nothing simulates inside a request, the `meter` crate and `[[price]]` table every new API is born with, cost now, at 5x and at 100x, and one question for Jim: Bear Down's support note promises the site "stays free", so does the website keep a free guide (first-party use shadow-billed, per the plan) while third parties and live updates pay?

Jim (2026-12-22) answered the question above: the website stays fully free, live updates included. Our own site is shadow-billed; only third-party API callers pay.
