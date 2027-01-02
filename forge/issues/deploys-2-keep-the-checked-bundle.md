---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 5: deploys off runners"
order: 52
added: 2026-12-25
---

Push Main builds `operate/events`' bundle once, in a job that holds no secret, and a second job hands it to the [deploy service](../../deploy/service/README.md), which keeps it by project and commit. The code is in; what is left needs the service live:

1. After the landing's first deploy, Jim approves the Infra Apply run that gives the Worker its address, `deploy.jimhillr.com`. Until then the `hand-over` job only warns.
2. Re-run that landing's `hand-over` job within a day (its artifact is kept that long), or wait for the next landing that deploys `operate/events`. Its summary must say HTTP 201 and the same SHA-256 as the `bundle` job's.
3. Then, in one small PR: `DEPLOY_URL = "https://deploy.jimhillr.com"` instead of `DEPLOY_PRIVATE` in `deploy/service/mise.toml`, so a deploy checks its `/version.json`, and make a missing address an error in `push-main.yml`.
4. Delete bundles after 3 days, not the shared default of 30: one bucket rule by name in `standards/scripts/free-tiers.sh`, as the backups have. That file rebuilds 46 projects, so it goes in the next PR that changes it anyway, and before a second project gets a `DEPLOY_BUNDLE`.
5. When the repository goes private, look at the first landing's `hand-over` job. GitHub's docs list no plan limit for identity tokens but don't promise them on GitHub Free either ([what we found](../docs/research/2026-12-deploy-builds.md#can-a-bundle-be-handed-over-checked-2026-12-31)).

$0 now, $0 to $1 a month with every project. Done when the deploy service has answered 201 for `operate/events`' bundle of a landing on `main`, ready for [deploys-4](deploys-4-first-target-from-our-runner.md) to upload.
