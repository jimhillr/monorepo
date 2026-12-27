---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 5: deploys off runners"
order: 50
added: 2026-12-06
---

Release from the deploy Worker, not push-main.yml ([plan](../docs/plans/2026-12-private-github.md), [deploy plan](../../deploy/docs/plans/2026-11-multi-forge-deploys.md)). The trusted run stores each project's built artifact in R2 by SHA; the deploy Worker uploads it through Cloudflare's API under its lease and writes /version.json; OpenTofu runs on our runner under the same lease; pane no longer needs its own redeploy (our job runner refreshes its eval results). Workers Builds (3,000 free minutes a month) is the second seat for Worker deploys. Done when push-main.yml, weekly-cd.yml and pane-redeploy.yml are deleted (about 1,700 minutes a day).

Every deploy and release workflow this covers (inventory in [operate's off-Actions plan](../../operate/docs/plans/2026-12-off-github-actions.md), 2026-12-19): push-main (deploy jobs), nightly-cd, pane-redeploy, tofu-state-deploy, tools-chores (chores binary to R2 by tree hash), nightly-downloads (game builds to R2), evals-store, infra-apply (OpenTofu as a Linux step) and infra-mint (moves to secret management, approved in pane). CI workflows stay on the forges per the relay design (Jim, 2026-12-19).

The eval results move with it: `store-evals` keeps a landed change's `ci` results by running `evals landed` on the plan of `chores main-deploy`. Both read files, so wherever the checks run, put each run's results where it can fetch them and drop the fetch step in `push-main.yml`.

Split into to-dos on 2026-12-25, after Jim's "migrating off of GitHub and onto our own runners in cloudflare" (2026-12-24): [deploys-1](deploys-1-delete-pane-redeploy.md) to [deploys-5](deploys-5-every-other-deploy.md), in order. Costs are in the [plan](../docs/plans/2026-12-private-github.md#deploys-off-github-what-they-cost). `tools-chores`, `nightly-downloads` and `evals-store` keep the homes listed above.
