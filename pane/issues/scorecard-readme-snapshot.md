---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Scorecards / Phase 3: replace the repo health badges"
order: 35
added: 2026-12-14
---

Add a job-engine job that regenerates the README's scorecard table from pane's scorecards (name, light, value, as-of time, link to the pane page) and commits it as a generated change auto-approved under [forge decision 0010](../../forge/docs/decisions/0010-generated-changes.md), only when the table changed ([pane decision 0002](../docs/decisions/0002-scorecards.md) point 5). Leave out every risk-domain scorecard while the repository is public (Jim, 2026-12-14: "Snapshot now, skip risk scores"); a test fails if one appears. No images fetched from pane.
