---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Per-user cost estimates / Phase 5: measured profiles"
order: 50
added: 2026-12-12
---

Add a monthly read-only job (a workflow running a `cost` subcommand, documented with no hidden crons) that reads Cloudflare's GraphQL analytics for each Worker and D1 database (requests, CPU, rows read and written, KV operations) and each product's own count of monthly active users, taken without tracking people, and writes measured per-user numbers beside the declared ones in a results file. It flags a gap over 3x as an issue file and regenerates `cost/pricing/default-traffic.toml` as the median of measured profiles. Read-only token minted per job; never put load on production (PERF-201). [Plan](../docs/plans/2026-12-per-user-cost-estimates.md#phases).
