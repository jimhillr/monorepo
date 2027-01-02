---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 5: deploys off runners"
order: 52
added: 2026-12-25
---

Push Main builds `operate/events`' bundle once, in a job that holds no secret, and a second job hands it to the [deploy service](../../deploy/service/README.md), which keeps it by project and commit. The service is live on `deploy.jimhillr.com` since 2027-01-02, but the first hand-over failed: it looked for its one artifact in a folder GitHub makes only for several. What is left:

1. Look at the `hand-over` job of the next landing that deploys `operate/events` (the one that fixes this does). Its summary must say HTTP 201 and the same SHA-256 as the `bundle` job's.
2. Delete bundles after 3 days, not the shared default of 30: one bucket rule by name in `standards/scripts/free-tiers.sh`, as the backups have. That file rebuilds 46 projects, so it goes in the next PR that changes it anyway, and before a second project gets a `DEPLOY_BUNDLE`.
3. When the repository goes private, look at the first landing's `hand-over` job. GitHub's docs list no plan limit for identity tokens but don't promise them on GitHub Free either ([what we found](../docs/research/2026-12-deploy-builds.md#can-a-bundle-be-handed-over-checked-2026-12-31)).

$0 now, $0 to $1 a month with every project. Done when the deploy service has answered 201 for `operate/events`' bundle of a landing on `main`, ready for [deploys-4](deploys-4-first-target-from-our-runner.md) to upload.
