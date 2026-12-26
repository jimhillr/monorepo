---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-20
---

Nightly CI (`nightly-ci.yml`, cron `0 10 * * 0`) and Nightly downloads (`nightly-downloads.yml`, cron `30 10 * * 0`) run only on Sundays now, like the CD run that became Weekly CD (`weekly-cd.yml`, 2026-12-20, Jim). Rename Nightly CI the same way (Weekly CI); leave Nightly downloads its name, since [that workflow retires](../docs/issues/forge-phase-1-downloads-to-r2.md), update the docs that still say they run nightly (`standards/docs/mise.md`, `REPOSITORY_STRUCTURE.md`, `jimhillr/workflow_tests`; the health table and `.github/workflows/README.md` say weekly since 2026-12-24), and fix pane's `[nightly]` signal in `pane/health.toml` (`stale_after_days = 1`, "didn't run last night"), which turns amber six days a week once it reads weekly runs. Evals triage (`evals-triage.yml`) still runs daily after them; decide whether it should move to Sundays too.
