---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-20
---

Stop sending GitHub pushes over git smart HTTP from Cloudflare's shared egress IPs, where GitHub's front door rate limits us for traffic that isn't ours ([relay-github-429-cause](relay-github-429-cause.md)). Recommended: the relay turns a pushed pack into GitHub REST Git Data calls (blobs, tree, commit, then update or create the ref) on `api.github.com` with the App installation token. Those calls count against the installation's documented limit (5,000 an hour or more) and answer with `x-ratelimit-*` and `x-github-request-id`, so a stop says exactly why. Agent pushes are small (a few files), so one push is a handful of calls; refuse a push above a size cap and send that branch to GitLab instead. The pack parsing is the work; keep it in a native-testable module like `git_relay`.

Other options looked at: a self-hosted git egress on Flux (own IP, more to run; fits the Forgejo plan later), Cloudflare dedicated egress IPs (Enterprise plan, cost), GitLab-first for every new branch (already the automatic fallback while GitHub is stopped, but leaves GitHub-recorded branches stuck).

Cost now: none (REST calls are free). At 5x and 100x: still within the installation limit at about 10 calls per push up to roughly 500 pushes an hour.

A change to secret management's code: its deploy needs Jim's second approval (standards decision 0010). Fits the move to the forge relay ([forge decision 0015](../../forge/docs/decisions/0015-relay-in-forge.md)) if that lands first.
