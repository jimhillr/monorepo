---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 14
added: 2026-12-21
---

Only if [github-git-429-probe](github-git-429-probe.md) shows the git 429s follow the outgoing address. Design, as a forge decision that amends rule 2 of [0019](../docs/decisions/0019-github-inside-its-documented-limits.md), sending the relay's and the gate's git to github.com from an address we don't share: a small pass-through with a fixed address that Workers reach over a Cloudflare Tunnel behind Access, forwarding only `jimhillr/monorepo.git` git paths to github.com and adding nothing ([research](../docs/research/2026-12-git-429-cause.md), option B). The token still comes from the Worker; the pass-through keeps no secret and logs no header.

The decision must cover: where it runs (a rented server now, about $5 a month, estimated and to be priced; or the Flux host when it exists), the vendor standard (two vendors and one self-hosted), what happens when it is down (the REST adapter in [`github_push.rs`](../../secrets/service/src/github_push.rs) stays as the fallback, switched from pane), how a 429 with no request id on the new address is handled (stop, and fall back, never retry), and turning off `push.negotiate` for relay pushes so a push is 2 requests, not 6. It needs Jim's sign-off for the new vendor and cost.

Cost now: about $5 a month if a server is rented (estimated), none on the Flux host. At 5x and at 100x: the same; one small server carries far more git than we send.
