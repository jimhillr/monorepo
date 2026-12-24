---
kind: todo
priority: backlog
tags: [agent-generated]
epic: CI minutes
added: 2026-12-24
---

Stop paying a whole runner minute for the `CI result` job in [pull-request-ci.yml](../../.github/workflows/pull-request-ci.yml): it only compares two job results, and GitHub bills it as a full minute on every PR run. Have the [merge gate](../merger/README.md) require `PR checks`, `plan` and every `ci (...)` check itself, or fold the answer into a job that already runs, then drop the job. The ruleset and the gate both name `CI result`, so change them in the same landing, and keep the rule that a skipped run never reads as a pass. Expected saving: one billed minute a PR run, about 2,100 a month at the 489 runs a week in the [measurement](../docs/research/2026-12-ci-minutes.md). Done when a docs-only PR run bills one minute less and a red project still blocks its landing.
