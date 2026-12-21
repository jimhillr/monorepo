---
kind: fix
priority: priority
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 15
added: 2026-12-20
---

Relay pushes to GitHub moved to its REST API at 23:09 UTC on 2026-12-20 ([PR 1802](https://github.com/jimhillr/monorepo/pull/1802)), yet at 23:37 UTC `/mint` showed a new 5-minute GitHub stop whose reason was "429 on a relayed git request; retry-after 300" with GitHub's HTML rate-limit page: the same undocumented front-door answer as the [incident](../../operate/docs/incidents/2026-12-20-github-push-rate-limit.md). So some relayed request still reaches github.com over git smart HTTP from Cloudflare. By the code ([`glue_relay.rs`](../../secrets/service/src/glue_relay.rs) `forward_git`) only a branch push goes through the API; a fetch or an `info/refs` read for a branch recorded on GitHub, and any push the API path doesn't take, are still forwarded as git. Which request it was is not known: the stop keeps the reason, not the route.

Fix, rule 2 of [forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md): the relay never sends git smart HTTP to github.com. Serve a fetch of a GitHub branch from GitLab when GitLab has the head, else build the answer from the REST API (`GET /git/commits`, `/git/trees`, `/git/blobs`) or refuse with the reason; add the route (service and branch) to every stop reason so the next one names its cause; and add a test that no `Forge::GitHub` route can reach `forward_git`'s upstream call. Then close [relay-github-429-cause](../../secrets/issues/relay-github-429-cause.md).

Cost now, at 5x and at 100x: none.
