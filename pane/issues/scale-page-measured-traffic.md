---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Scale page / Phase 2: measured users and traffic"
order: 20
added: 2026-12-23
---

Fill the Scale page's "Users a month" column ([pane decision 0004](../docs/decisions/0004-scale-page.md), PANE-016) with real numbers. A deterministic job on the job engine (operate decision 0003, never an agent or a forge cron) reads, once a day, each `preview` or `live` product's last 30 days from Cloudflare's GraphQL analytics (Worker requests, CPU, D1 rows, KV operations per Worker and database, read-only token minted per run) and the monthly active users each product counts without tracking anyone (a count of distinct signed-in accounts, or none for products without sign-in: say so rather than estimate), and reports it the way pane takes pushed reports today. `pane_snapshot` (or pane's Worker, if pushed reports land in its own store) puts it in `ProductTraffic::measured_mau` and the measured per-user numbers beside the profile, and the page says "measured" instead of "a guess". Shares the job with cost/issues/per-user-estimates-phase-5-measured-profiles.md, which turns the same numbers into measured profiles; do them as one job. Never put load on production (PERF-201).

Bear Down counts daily visitors and visits itself since [its decision 0023](../../bear_down/docs/decisions/0023-count-visitors-without-tracking.md), with a month as a range because fans have no sign-in; the other products have a to-do each (epic "Count visitors and visits"). Read those from the product, and show a range as one.
