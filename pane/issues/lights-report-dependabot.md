---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Traffic lights and read-only API / Phase 1: lights live"
order: 20
added: 2026-12-23
---

Give the "Threats: Dependabot" light a reporter. Its badge is GitHub's dynamic `dynamic/dependabot/dependabot-updates` workflow, which `pane_model::lights::workflow_file` doesn't read and which can't trigger `workflow_run`, so since [pane decision 0003](../docs/decisions/0003-traffic-lights-and-read-only-api.md) point 4 was amended (jobs push, 2026-12-23) its light is red as "No report". Either teach `pane-report.yml`'s backfill and `workflow_file` the dynamic path (`GET /repos/<repo>/actions/workflows/dependabot-updates`'s runs, `run_url` as usual), or move the check to a scorecard the job engine posts. The same goes for "Eval coverage" (a stored result with no workflow) until `scorecards-replace-repo-health` lands. Test: the row's light is green with a fresh report. $0.
