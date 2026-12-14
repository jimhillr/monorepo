---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Scorecards / Phase 3: replace the repo health badges"
order: 30
added: 2026-12-14
---

As each repo-health row's workflow moves onto the job engine (operate 0003 phase 3), turn it into a scorecard file in its owning project and switch its README badge to pane's `/scorecards/<id>.svg`, one PR per row; `chores scorecards` generates the README table. When the last row moves, retire `standards/repo-health.toml` and HLT-001. Risk-domain rows stay private ([pane decision 0002](../docs/decisions/0002-scorecards.md) point 5).
