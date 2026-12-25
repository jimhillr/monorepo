---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Per-user cost estimates / Phase 5: measured profiles"
order: 50
added: 2026-12-12
---

Add a monthly read-only job (a workflow running a `cost` subcommand, documented with no hidden crons) that reads Cloudflare's GraphQL analytics for each Worker and D1 database (requests, CPU, rows read and written, KV operations) and each product's own count of monthly active users, taken without tracking people, and writes measured per-user numbers beside the declared ones in a results file. It flags a gap over 3x as an issue file and regenerates `cost/pricing/default-traffic.toml` as the median of measured profiles. Read-only token minted per job; never put load on production (PERF-201). [Plan](../docs/plans/2026-12-per-user-cost-estimates.md#phases).

Bear Down counts daily visitors and visits itself since [its decision 0023](../../bear_down/docs/decisions/0023-count-visitors-without-tracking.md), with a month as a range because fans have no sign-in; the other products have a to-do each (epic "Count visitors and visits"). Read those from the product, and show a range as one.
