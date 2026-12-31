---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 5: deploys off runners"
order: 52
added: 2026-12-25
---

Build a deploy's bundle once, after landing, in a job that holds no secret, and hand it to our side to upload. The first plan was to build it in the pull request's checks. [Measured on 2026-12-30](../docs/research/2026-12-deploy-builds.md), that costs about 1.9 times the compile minutes, and 36% of deploys would build after landing anyway ([deploy 0001, amendment](../../deploy/docs/decisions/0001-deploy-domain.md)).

1. Split Push Main's project job for one project, `operate/events`: a build job runs `mise run release` with no environment, no secret and no `id-token` permission, and keeps the bundle with its SHA-256 as an artifact for one day.
2. A second, small job, which runs no project code, sends it to the deploy Worker with its GitHub Actions identity token, as `pane-report.yml` already does for pane. The Worker checks the repository, the workflow file, that the ref is `main` and that the commit is on `main`, then stores the bundle by project and commit.
3. The bundles live in a private R2 bucket only the deploy Worker is bound to, deleted after 3 days (10 GB free, then $0.015 a GB-month). So no R2 key exists to mint or leak. The bucket and its binding come from `infra`, and Jim approves them before anything is created.
4. Before building it, check two things: that identity tokens work in a private repository on GitHub Free, and how large each bundle is against the size of request a Worker accepts. A Container image goes to its registry, not here ([deploys-5](deploys-5-every-other-deploy.md), row 3).

This also takes the deploy token away from project build code ([deploy-token-reaches-project-build-code](../../deploy/issues/deploy-token-reaches-project-build-code.md)). It adds no compile minutes and does not shorten the compile; [push-main-p90](push-main-p90-under-budget.md) does that. About $0 to $1 a month. Done when the deploy Worker holds `operate/events`' bundle for a landing on `main`, checked by hash, ready for [deploys-4](deploys-4-first-target-from-our-runner.md) to upload.
