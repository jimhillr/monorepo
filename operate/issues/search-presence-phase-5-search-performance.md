---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Search presence / Phase 5: weekly search performance"
order: 50
added: 2026-12-20
---

Add `chores search performance` (weekly job): clicks, impressions,
click-through rate and position per site and top page from Search
Console's Search Analytics API and Bing's query stats, plus rich result
errors, kept as records on the data branch and shown on a pane page.
File an issue when a site with at least 100 impressions a week drops more
than 30% below its last four weeks, or a new rich result error appears
(WEB-509, WEB-510 in [web.md](../../standards/docs/web.md)). Then turn on
the monthly `search-health` audit (WEB-513) for each public product.
