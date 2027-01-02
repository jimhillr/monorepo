---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
---

# Phase 2: deploy jimhillr-deploy and move app deploys to it

Deploy the Worker, Durable Objects and Workflow on Workers Free, with no payment method. Move the Cloudflare app deploy token from forge secrets into the Worker's secrets. Take each bundle from the service's own bucket, where Push Main's job hands it over (built once after landing, [decision 0001](../decisions/0001-deploy-domain.md), amendment of 2026-12-30). Stop rendering app deploy jobs in `chores forge render`. pane reads deploy records. Turn on auto-rollback with pins, using Cloudflare's own version history. Amend forge decision 0001's GitLab unblock level 3 to mean "the gate sends merged events to deploy" instead of "Cloudflare tokens as GitLab variables".

What [deploy/service](../../service/README.md) needs first: Cloudflare's API in place of the stand-in (`src/cloud.rs`), the target map ([phase 1](deploy-phase-1-targets.md)), `DEPLOY_WEBHOOK_SECRET` from Infra Mint for it and the event hub, a page to Jim for every `rolled_back` and `broken`, and a signed-in way for only Jim to unpin. Rehearse on a sandbox target before any real one.

Then subscribe: the `DEPLOY` binding in the hub's `wrangler.toml`, and `state = "on"` in [deploy-service.toml](../../subscriptions/deploy-service.toml). A `seq` can be missing, because a change from a fork, or a main the gate took over by hand, has no event. So the service must notice a gap and ask every target for the newest commit, or the missed change waits for the next one to its target.
