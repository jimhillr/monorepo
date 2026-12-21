---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-21
---

Make Worker deploys hold their order in CI, so a landing that adds a Worker and a service binding to it can't fail. On 2026-12-21 [PR 1840](https://github.com/jimhillr/monorepo/pull/1840) added `forge/probe` and a `PROBE` binding to it in `secrets/service`. Secret management did not go live, most likely for these two reasons (the run log was not readable from a session):

1. **A Worker project without `DEPLOY_URL` never deploys on a deploy-only landing.** `mise-projects.yml` keeps only projects with a `DEPLOY_URL` when `deploy_only` is set, but deploys every affected project otherwise, so the same project deploys or not depending on the landing's mode. The `cloudflare-worker.toml` comment calls `DEPLOY_URL` optional. Make `chores` (or the audit) fail a Worker project that has no `DEPLOY_URL`, or list Worker projects by their `wrangler.toml` instead.
2. **Projects deploy in parallel**, so a binding's target may not exist yet when the Worker that binds it deploys, and Cloudflare refuses the binding. In the shared `deploy` task, before `wrangler deploy`, wait (up to about 15 minutes, checking every 20 seconds with the deploy token) for every `[[services]]` target in `wrangler.toml` to exist on the account, then fail with a message naming the missing Worker. The same job run's sibling deploy then creates it in time.

Both touch `standards/tasks/cloudflare-worker.toml`, `standards/scripts/` or `.github/workflows/mise-projects.yml`, which redeploys every Worker project on landing, and the workflow is Jim-only. So land them together, at a quiet time, and say so on the PR. $0.
