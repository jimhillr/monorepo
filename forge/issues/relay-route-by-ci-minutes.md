---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

Jim, 2026-12-19: "use gitlab always if there are ci minutes, only then use github until it's minutes are up and then use cloudflare containers after that" ([forge decision 0015 addendum](../docs/decisions/0015-relay-in-forge.md#addendum-jim-2026-12-19-2248-utc-pick-the-forge-by-ci-minutes-left)). In the relay's routing rules (`routing.rs`, in `forge/relay` once [phase 2](relay-worker-phase-2-build.md) moves it), replace the `FORGE_DEFAULT` and `GITLAB_MINUTES_LOW` knobs with: GitLab while its monthly CI minutes last, then GitHub while its minutes last, then the Cloudflare Containers CI seat ([issue](private-github-containers-seat.md)), falling back to GitHub until that seat is on. Keep skipping stopped forges and keep each branch on the forge it got. The relay needs minutes left per forge: have the daily CI minutes job (`chores forge minutes`) push the numbers to the relay (a KV value or the relay's Durable Object) rather than the relay calling forge billing APIs on every push. Unit tests for every step of the order. $0.
