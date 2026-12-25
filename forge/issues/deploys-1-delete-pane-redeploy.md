---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 5: deploys off runners"
order: 51
added: 2026-12-25
---

Delete `.github/workflows/pane-redeploy.yml` once our job runner has refreshed pane's eval results live. The runner's `eval-results` step ([operate/job_runner](../../operate/job_runner/README.md)) writes `reports/requirements.json` every 6 hours and pane shows it when it is newer than its build, so the redeploy only repeats that.

1. Check one live run first. After a store on the `evals-results` branch, a Project page on [pane](https://pane.jimhillr.com) shows a run newer than pane's last deploy. Pane is behind Cloudflare Access, so ask Jim to look.
2. Delete the workflow, `jimhillr/workflow_tests/tests/pane_redeploy_workflow_tests.rs`, its section in `.github/workflows/README.md`, its entry in `forge/ci-budgets.toml`, and its name in the `WORKFLOWS` list and `workflow_run` list of `pane-report.yml`.
3. Replace its row in `standards/repo-health.toml` with a light for the runner's job, as the workflow audit has, so a job that stops is seen.
4. Fix the lines that still name it: `pane/cloudflare/mise.toml` and the [private GitHub plan](../docs/plans/2026-12-private-github.md).

$0 a month. This removes one GitHub workflow but does not shorten the wait for the other deploys; [deploys-2](deploys-2-keep-the-checked-bundle.md) to [deploys-4](deploys-4-first-target-from-our-runner.md) do that.
