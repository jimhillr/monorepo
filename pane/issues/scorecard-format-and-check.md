---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Scorecards / Phase 1: format and checker"
order: 10
added: 2026-12-14
---

Add the scorecard file format from [pane decision 0002](../docs/decisions/0002-scorecards.md) (`<project>/scorecards/<id>.toml`: name, domain, rule, metric, thresholds, source job and key, stale_after; never the current value) and a `chores scorecards` command that lists them, checks each names a real rule ID, an existing job file and a `Domain` from `jimhillr/model`, and runs in the audit. Add the rule to the standards (one line in AGENTS.md pointing at the decision). Done when one example scorecard passes the check and a broken one fails it.
