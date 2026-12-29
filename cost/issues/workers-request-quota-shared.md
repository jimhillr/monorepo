---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Every Worker shares the account's Workers requests (`workers_requests_per_day` in `standards/radar/limits.toml`; Pages Functions count too). Since Workers Paid went on (2026-12-15) there is no daily cap: the plan includes 10 million a month, then bills $0.30 a million. Every public Worker is reachable, and only telemetry has a rate limiter, which runs after Cloudflare has already counted the request. So a flood at any one URL, even a 404 path, now runs up the Cloudflare bill past its $10 budget instead of stopping the Workers. Decide with Jim, with cost: (a) routes on a `jimhillr.com` zone with the Free plan's one WAF rate-limiting rule, counted before the Worker runs, $0; (b) dev-plane Workers in a separate free Cloudflare account, $0 but one more account to run; or (c) accept it and alert at 80% from the job engine's usage check. Write the choice into `standards/docs/free-tiers.md`. Found by the [services audit](../../standards/docs/audits/2026-11-29-services-pattern-drift.md#4-one-flood-stops-every-worker), finding 4.
