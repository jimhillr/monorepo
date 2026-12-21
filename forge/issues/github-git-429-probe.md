---
kind: todo
priority: priority
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 12
added: 2026-12-21
---

Prove what GitHub's front door keys its git 429 on, so the last hop to GitHub can go back to standard git or stay on REST for a reason we measured ([research](../docs/research/2026-12-git-429-cause.md), asked by Jim on 2026-12-21). Jim said yes on 2026-12-21 ("Run the probe."): a deliberate, time-boxed exception to rule 2 of [forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md), noted there.

Built: the [forge/probe](../probe/README.md) Worker (`jhr-sv-p1-hqgzc06v`) and, in [secret management](../../secrets/service/README.md), a read-only `probe_token` RPC method and `GET`/`POST /probe`. Each run reads the Cloudflare site, the outgoing address (twice, from httpbin, which is not on Cloudflare), sends GitHub one authenticated `info/refs` read, and keeps a row; after a 429 it makes one `GET /rate_limit` and waits for `Retry-After`. Rows and state live in a SQLite Durable Object rather than D1 (no new database, token scope or migration for a week of rows), and its alarm is the timer, since the account's Cron Triggers are all in use (FT-004).

**Do this on or after 2026-12-28 21:00 UTC.** The probe started on 2026-12-21 at 20:59 UTC (`POST /probe`) and stops itself on 2026-12-28 at 20:59 UTC. Rows with `echo_server` = `cloudflare` and an IPv6 address came before [PR 1862](https://github.com/jimhillr/monorepo/pull/1862) moved the address read off httpbin (which is behind Cloudflare); leave them out.

What is left:

1. During the week (optional): `POST /probe` on secret management a few times, so rows started by a request exist.
2. On or after 2026-12-28 21:00 UTC, `GET /probe?limit=1100`, add a results section to the research with the table of answers by address, site and trigger, and name which row of its "What the week tells us" table we are in. In the same PR delete `forge/probe`, its record, the `PROBE` binding, `probe_token`, `GET`/`POST /probe`, the exception in 0019 rule 2 and this file, and retire the Worker in [standards/resources.toml](../../standards/resources.toml). Then open the PR that decides the last hop ([github-git-own-address](github-git-own-address.md) or staying on REST).

Cost now: none (about 150 Worker runs and Durable Object writes a day, inside the free amounts). At 5x and at 100x: the same; it does not grow with use.
