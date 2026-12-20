---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Every Worker shares the account's 100,000 Workers requests a day (`workers_requests_per_day` in `standards/radar/limits.toml`; Pages Functions count too). All five Workers are public on `*.workers.dev`, and only telemetry has a rate limiter, which runs after Cloudflare has already counted the request. So a flood at any one URL, even a 404 path, can use up the day and leave secret management (agent tokens) and pane failing with error 1027 until 00:00 UTC, and possibly the merger's cron too. Decide with Jim, with cost: (a) routes on a `jimhillr.com` zone with the Free plan's one WAF rate-limiting rule, counted before the Worker runs, $0; (b) dev-plane Workers in a separate free Cloudflare account, $0 but one more account to run; or (c) accept it and alert at 80% from `all-free-tier-usage.yml`. Write the choice into `standards/docs/free-tiers.md`. Found by the [services audit](../standards/docs/audits/2026-11-29-services-pattern-drift.md#4-one-flood-stops-every-worker), finding 4.
