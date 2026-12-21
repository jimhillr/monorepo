---
kind: todo
priority: priority
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 80
added: 2026-12-20
---

GitHub "does not automatically redeliver failed deliveries" ([GitHub's documented limits](../docs/research/2026-12-github-limits.md)), and nothing of ours looks for them, so an approval or a green check whose webhook failed waits for the poll.

Every 10 minutes, from the merger's cron, list the gate App's deliveries since the last sweep (`GET /app/hook/deliveries`, signed with the App's JWT), and ask GitHub to redeliver each one whose status is not `OK` and that has not since succeeded (`POST /app/hook/deliveries/{id}/attempts`), at most 10 a sweep, a second apart. The reviewer App gets the same sweep. Count failed and redelivered deliveries in the [limits ledger](github-limits-ledger.md), and note a delivery GitHub marks `throttled_at`. Rule 4 of [forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md); do this before [gate-poll-is-a-slow-backstop](gate-poll-is-a-slow-backstop.md).

Cost now, at 5x and at 100x: none; about 6 App calls an hour for each App.
