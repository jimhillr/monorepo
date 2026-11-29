# Break-glass deploy

For Jim only, when `jimhillr-deploy` is down or wrong and a service must change now.

1. Freeze: if the deploy Worker answers, run `chores deploy freeze`.
2. Pick the version to roll back to in the Cloudflare dashboard (Workers > Deployments, or Pages > Deployments). Cloudflare keeps them, so nothing needs rebuilding.
3. Switch it. In the Cloudflare dashboard, roll back the Worker or Pages project to that version. This works from a phone.
4. For infra, run the infra job by hand on the primary forge with `DEPLOY_BREAK_GLASS=1`, which takes no lease. A stuck state lock is released with `tofu force-unlock <ID>`. Restoring a state version uses the query in `tofu_state/README.md`.
5. Record it. When the service is back, `chores deploy record-break-glass <target> <version>` writes what you did. The target stays pinned until you unpin it.

Until phase 2, deploys still run on the primary forge's CI, and break-glass is a manual run of `push-main` with `project` and `ref`, as today.
