---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 90
added: 2026-12-20
---

The gate reads GitHub every other minute, up to 45 calls a run and none conditional, although its webhook already triggers a read on every event that can make a change ready ([`coord_glue::tick`](../merger/src/coord_glue.rs), [callers audit](../docs/research/2026-12-github-callers.md) gap 4). GitHub: "subscribe to webhook events instead of polling" ([GitHub's documented limits](../docs/research/2026-12-github-limits.md)).

After [gate-webhook-answers-first](gate-webhook-answers-first.md) and [gate-redelivers-failed-webhooks](gate-redelivers-failed-webhooks.md) are live: poll GitHub every 10 minutes; send `If-None-Match` with the stored ETag on `git/ref/heads/main` and on the open pull requests list, and read single pull requests only when the list answered 200, and then only those whose `updated_at` moved. A 304 doesn't count against the hourly limit. Read `standards/reviewers.toml` and collaborators at most once an hour, keyed on main's SHA. Keep the ETags in the coordinator's Durable Object. Skip the poll when the [limits ledger](github-limits-ledger.md) says 75% of the hour is used. Rule 4 of [forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md).

Cost now, at 5x and at 100x: none; cuts the gate's reads from up to 1,350 an hour to under 300.
