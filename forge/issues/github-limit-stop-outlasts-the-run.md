---
kind: fix
priority: priority
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 20
added: 2026-12-20
---

The gate and the reviewer end only the current run on a GitHub limit answer, read neither `Retry-After` nor `x-ratelimit-reset`, and don't see a secondary limit at all (a 403 with `x-ratelimit-remaining` above 0 and a "rate limit" message), so the next cron run calls GitHub again within a minute ([`merger/src/github_glue.rs`](../merger/src/github_glue.rs) `Hub::send`, [`reviewer/src/github_glue.rs`](../reviewer/src/github_glue.rs) `send_raw`). GitHub says calling while limited "may result in the banning of your integration" ([GitHub's documented limits](../docs/research/2026-12-github-limits.md)).

Fix, rule 3 of [forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md): put one pure function in the `forge` crate that names a limit answer (any 429; a 403 with remaining 0, a `Retry-After` header or "rate limit" in the body) and works out the wait (`Retry-After`, else the reset time when remaining is 0, else one minute, doubling on each repeat up to an hour). The relay's [`changes::is_rate_limit`](../../secrets/service/src/changes.rs) and [`policy::wait_secs`](../../secrets/service/src/policy.rs) are the starting point; move them there and have the relay use the shared one. The gate keeps the stop in the coordinator's Durable Object and the reviewer asks it over the service binding, so every run, cron and webhook checks the stop before its first call and makes none inside it, reads included. Keep GitHub's headers, request id and message with the stop, and show it on `/v1/state`. Tests cover each kind of answer and the doubling.

Cost now, at 5x and at 100x: none.
