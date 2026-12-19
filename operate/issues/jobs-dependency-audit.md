---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 25
added: 2026-12-19
---

Move the daily part of `all-dependency-audit.yml` to the job engine ([plan](../docs/plans/2026-12-off-github-actions.md)). Read lockfiles from main and query OSV's HTTP API (api.osv.dev, batch query) instead of running tools on a runner; the workflow-lint half is CI and stays in PR CI. Done when the job reports the same advisories as one workflow run and the schedule is removed.
