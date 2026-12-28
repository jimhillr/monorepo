---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-28
---

Check automatically that pane's **Run now** works on the live job runner, so nobody has to press a button to find out. [PR 2319](https://github.com/jimhillr/monorepo/pull/2319) tested it only on a local copy without the Container.

1. **The runner's half.** Have the daily workflow audit cron (10:35 UTC) start its run the way a press does: `POST /start/workflow-audit` to the `starter` object, whose alarm runs the check. Then pane's "Threats: workflows" light goes red when hand starts break. Don't count a cron's start against the three a day for people.
2. **Pane's half.** After each deploy, have the smoke tests ([to-do](../../pane/issues/smoke-tests-after-deploy.md)) read `GET /api/jobs/workflow-audit/run`, which starts nothing, and expect the runner's answer. That proves the `JOB_RUNNER` binding. The route answers only a person today, so let the Access service token read it, and keep `POST` for people only ([pane decision 0006](../../pane/docs/decisions/0006-start-checks-from-pane.md)).

Done when both run on their own and a broken start turns a light or a deploy red.
