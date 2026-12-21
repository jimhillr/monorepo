---
kind: fix
priority: priority
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 30
added: 2026-12-20
---

The gate and the reviewer sign a new App JWT, look up the installation and make a new installation token on every run and for every job inside a webhook (`Hub::sign_in_with` in [`merger/src/github_glue.rs`](../merger/src/github_glue.rs), `GitHubClient::sign_in` in [`reviewer/src/github_glue.rs`](../reviewer/src/github_glue.rs)): at least 30 tokens an hour for the gate with nothing happening. GitHub: "You should cache tokens that you create" ([GitHub's documented limits](../docs/research/2026-12-github-limits.md)). Pane does the same on each read ([`pane/cloudflare/src/lib.rs`](../../pane/cloudflare/src/lib.rs)).

Fix, rule 7 of [forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md): keep the installation id for good and each token, one for each set of permissions, until 10 minutes before it expires, as the relay does ([`secrets/service/src/glue.rs`](../../secrets/service/src/glue.rs) `forge_token`). Hold it in the isolate, and in the coordinator's Durable Object for the gate so cold starts don't mint again. Never log or return it. Budget: 4 new tokens an hour for each App. Pane's App follows in the same change or its own.

Cost now, at 5x and at 100x: none; it removes about 60 calls an hour.
