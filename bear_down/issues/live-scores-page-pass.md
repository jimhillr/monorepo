---
kind: todo
priority: priority
tags: [agent-generated]
epic: Live scores site pass
order: 20
added: 2026-12-13
---

Step 3 of gating the live scoreboard ([cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)), once Infra Mint has made the `jimhillr-bear-down` Turnstile widget ([runbook](../../standards/docs/runbooks/turnstile-widgets.md)). Commit its public sitekey in `web/src/live.rs`; when set, the page loads Turnstile (`render=explicit`) only when it is about to read live scores, runs the invisible widget with action `api-pass`, posts the token to `POST /v1/pass` on the live host, keeps the pass in memory only, sends it as `Authorization: Bearer` to `/v1/live/scoreboard.json`, and asks for a new pass a minute before `expires_at` or after a 403. On `pass_unavailable` it falls back to the old address while that is open. Add `https://challenges.cloudflare.com` to `script-src` and `frame-src` in `web/public/_headers` (a test keeps them in step), a Turnstile line to the privacy note and user guide, and a Playwright test against a stubbed Worker and Turnstile's test sitekey. $0, about 1 session.
