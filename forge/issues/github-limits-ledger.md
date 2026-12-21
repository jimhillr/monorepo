---
kind: todo
priority: priority
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 50
added: 2026-12-20
---

Nobody can see how close each GitHub identity is to its limits ([callers audit](../docs/research/2026-12-github-callers.md) gap 9). Build the ledger of rule 10 in [forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md).

Every GitHub answer the gate, the reviewer and the relay receive updates one small record for that identity: `x-ratelimit-limit`, `-used`, `-remaining`, `-reset` and `-resource` (GitHub calls these headers "the authoritative source"), plus our own counts for what GitHub can't report: content-making calls this minute and this hour, ref moves this minute, tokens made this hour. A limit answer adds an entry with the time, status, endpoint, `Retry-After`, `x-github-request-id` and the first 200 characters of GitHub's message; keep the last 20. Store it in the Durable Object each Worker already has, written at most once a run. Serve it as JSON, with no token or key in it, from the merger's `/v1/limits` and secret management's status, in one shape that GitLab's headers (`ratelimit-*`) can fill later.

Then act on it: warn at 50% of the hourly limit, skip the poll at 75%, stop everything but landing at 90% (the budgets table in the decision).

Cost now, at 5x and at 100x: none; one Durable Object write a run.
