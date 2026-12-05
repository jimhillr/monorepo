---
kind: todo
priority: priority
tags: [agent-generated]
epic: "reliability / Phase 3: static hosting second seat"
order: 10
added: 2026-11-29
---

Research only, no changes: can jimhillr.com be answered by Cloudflare and a second DNS host at once on Cloudflare's free plan, given that our sites use proxied records? Write up the options (two name-server sets, a non-proxied setup, or a registrar-level name-server switch as the failover), the switch time for each, and the price of each candidate now, at 5x and at 100x, in reliability/docs/plans/. This decides how the switch for static hosting and services works (rows 2, 3 and 5 of reliability/docs/vendors.md).
