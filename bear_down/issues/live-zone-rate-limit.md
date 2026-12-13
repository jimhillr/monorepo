---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Real time / Phase 2: Live scores"
order: 23
added: 2026-12-13
---

Add a rate limiting rule for the live Worker's host in infra's `jimhillr.com` zone (`bear-down-live.jimhillr.com` today, `api.bear-down.jimhillr.com` if the planned API host move (issue `live-scores-api-host`) lands), so a flood is blocked at the edge before it spends the account's 100,000 Worker requests a day (the Worker's own 30,000 cap only protects BALLDONTLIE's quota, and every request still counts against the account). Steps, in one infra PR: (1) add `rules.ratelimit.*` (characteristics, period, requests_per_period, mitigation_timeout) to `ruleset` in `infra/terrars_cloudflare.json` and run `mise run bindings` where `registry.opentofu.org` is reachable (CI is; the agent sandbox on 2026-12-13 was not); (2) a `http_ratelimit` zone ruleset in a new small file beside `infra/src/stacks/zones.rs`, one `block` rule matching that host, counted per IP and colo over 10 seconds (the free plan allows one rule, a 10-second period and a 10-second block); a fan's page polls at most once every 10 seconds, so 20 requests in 10 seconds per IP leaves room for a few tabs behind one address; (3) map `cloudflare_ruleset` phase `http_ratelimit` in `infra/src/scopes.rs` and declare the zone permission it needs on the apply token, which is a permission change Jim approves in pane ([iam/AGENTS.md](../../iam/AGENTS.md)). Check the free plan's limits in Cloudflare's docs first. Update [docs/isolation.md](../docs/isolation.md), which calls the rule planned. The site pass stops scripts reading the scores, but not requests reaching the Worker, so the rule is still needed after it.
