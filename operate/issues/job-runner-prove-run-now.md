---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-28
---

Check automatically that pane's **Run now** works on the live job runner, so nobody has to press a button to find out. [PR 2319](https://github.com/jimhillr/monorepo/pull/2319) tested it only on a local copy without the Container.

The runner's half is built: the daily workflow audit (10:35 UTC) starts the way a press does, so pane's "Threats: workflows" light turns red when that breaks ([job runner](../job_runner/README.md), "Started by hand"). Left is **pane's half**: after each deploy, have the smoke tests ([to-do](../../pane/issues/smoke-tests-after-deploy.md)) read `GET /api/jobs/workflow-audit/run`, which starts nothing, and expect the runner's answer. That proves the `JOB_RUNNER` binding. The route answers only a person today, so let the Access service token read it, and keep `POST` for people only ([pane decision 0006](../../pane/docs/decisions/0006-start-checks-from-pane.md)).

Done when a deploy of pane that can't reach the runner turns red.
