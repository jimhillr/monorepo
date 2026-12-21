---
kind: fix
priority: priority
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 10
added: 2026-12-20
---

The forge merger still fetches and pushes git to GitHub over smart HTTP from Cloudflare ([`src/land_glue.rs`](../merger/src/land_glue.rs)), the same shared egress IPs GitHub's front door rate limited on 2026-12-20 ([incident](../../operate/docs/incidents/2026-12-20-github-push-rate-limit.md)). Since that incident a 429 on its git holds all leases for GitHub's `Retry-After` (15 minutes when it doesn't say, `State::git_wait` in [`src/coord.rs`](../merger/src/coord.rs)) instead of the cron trying again every 2 minutes, but landing still stops while GitHub limits us.

Lasting fix: move the merger's GitHub git onto the REST API, as the relay did ([`secrets/service/src/github_push.rs`](../../secrets/service/src/github_push.rs)). Pushing main means one tree call per new tree, one commit call and a ref update, with a check that GitHub made the same SHA (main must match on both forges). Reading a head's history (`fetch` with `tree:0`) has no one-call API equivalent; read it from GitLab when the head is there, and through `GET /git/commits` otherwise. The atomic main-plus-branch push (PRs shown merged) becomes two ref calls. Share the pack and plan code with the relay once it moves to `forge/relay` ([forge decision 0015](../docs/decisions/0015-relay-in-forge.md)).

Cost now: none (REST calls are free; about 5 to 10 content calls a landing, inside GitHub's 500 an hour). At 5x and 100x: the same per landing; 100x the landings would need batching under the hourly content limit.
