---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Generated changes / Phase 1: generator App and data schema"
order: 10
added: 2026-12-07
---

Give pane its own generator identity and a schema for the data it will write into the repo ([forge decision 0010](../../forge/docs/decisions/0010-generated-changes.md)). Write the human task and runbook (`write-issue` skill) for Jim to create the GitHub App `jimhillr-pane-app` (contents and pull requests write on jimhillr/monorepo only; key held by the secrets broker, never in pane's repo or state). Pick pane's first data folder (such as `pane/data/<feature>/`), define its Rust types in `pane/model`, and add a test to pane's CI that parses every file under that folder, so CI on main validates every generated change. Done when the human task, runbook and schema test land.
