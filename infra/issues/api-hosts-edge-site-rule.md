---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Site-only API protection / Phase 3: edge filter"
order: 30
added: 2026-12-23
---

Phase 3 of the [site-only API protection plan](../../cost/docs/plans/2026-12-site-only-api-protection.md) ([cost decision 0006](../../cost/docs/decisions/0006-site-only-apis-bounded-per-client.md), points 6 and 7). In the cloudflare stack: (1) one WAF custom rule per zone that blocks a request to an API host unless it is a health or version path, or carries `Origin` equal to the product's site (and `Sec-Fetch-Site: same-site` if the Free plan's rules can read it; check first), built from each product's `docs/api.toml` `host` and `site` like the rate limiting rule ([api-hosts-edge-rate-limit](api-hosts-edge-rate-limit.md)); test that the page's own calls, its CORS preflights and the deploy's `/version.json` read all pass. It is a filter that makes lazy floods free, not the guard. (2) Two named switches for when the $5 billing alert fires, each a one-line PR applied by Infra Apply: the API host's rate limit lowered from 20 to 6 requests in 10 seconds, and the API host blocked at the edge; write the runbook in `infra/docs/runbooks/` from the plan's "If the bill alert fires". (3) Bear Down's Turnstile widget from Invisible to Managed mode (Infra Mint makes the widget; the page's `sitepass.rs` must give the widget a visible holder for the rare checkbox, with before and after screenshots). $0: custom rules and Turnstile are free. About 1 session.
