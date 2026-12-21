---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-20
---

GitHub's git endpoint answered the relay with 429 three times on 2026-12-19 and 12-20, then again on every push from 19:02 UTC Dec 20 ([incident 2026-12-20-github-push-rate-limit](../../operate/docs/incidents/2026-12-20-github-push-rate-limit.md)). Tokens are cached (PR 1762) and clones go to GitLab (PR 1761), so GitHub's git endpoint sees only pushes, and the 02:43 UTC hit came on one small push with every other thread paused.

What PR 1761's stop reason showed on Dec 20 (measured, from `/mint` at 19:20 UTC): `retry-after 300`, `server cloudflare`, a `cf-ray`, the body of GitHub's HTML "Rate limit · GitHub" page, and **no** `x-github-request-id` or `x-ratelimit-*` headers. GitHub's limits on an App or token answer in JSON with those headers. So the answer comes from GitHub's front door, not from the App's limits (estimated). The likely key is the client IP, and a Worker's outgoing IPs are shared with every other Cloudflare customer, so traffic we don't control can spend the limit (estimated; GitHub doesn't document a git-over-HTTPS limit). Without a request id, a support ticket has nothing to quote.

Done here: a fetch on a branch's push URL no longer reaches a stopped forge (`routing::branch_fetch_forge`), because each request that reaches GitHub during a stop can draw another 429 and re-arm it.

Dec 20, 23:37 UTC: a thread got the same 429 "on a relayed git request" after pushes had moved to the API. The cause was push negotiation: with `push.negotiate` on (the cloud container's `~/.gitconfig` sets it), `git push` runs `fetch --negotiate-only` on the push URL, and the relay read a GitHub branch's push URL from GitHub over git. Now that fetch, and every other relay read, comes from GitLab (`routing::branch_fetch_forge`), and the relay refuses to speak git to GitHub unless `GITHUB_PUSH = "git"`.

To close: the lasting fix (pushes through GitHub's REST API, [`src/github_push.rs`](../service/src/github_push.rs)) is built. Close this file once the deployed relay has pushed through the API for a day with no git-endpoint 429, or when a 429 shows `x-github-request-id` (then the cause is ours to fix, and the id goes to GitHub support). Move this to the forge relay with [forge decision 0015](../../forge/docs/decisions/0015-relay-in-forge.md).

Dec 21: the deep dive Jim asked for is [2026-12-git-429-cause](../../forge/docs/research/2026-12-git-429-cause.md). It rules out a missing token, the user agent, our volume and the protocol, and leaves the shared outgoing address as the likely cause, to be proved by [github-git-429-probe](../../forge/issues/github-git-429-probe.md).
