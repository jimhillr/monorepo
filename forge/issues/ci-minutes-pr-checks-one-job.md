---
kind: todo
priority: priority
tags: [agent-generated]
epic: CI minutes
order: 20
added: 2026-12-06
---

Pull Request CI runs six small jobs per push (Secret scan, Dependency audit, Workflow audit, Security summary, Cost summary, Resource entries) plus CI result; each is billed a whole minute though most run 10 to 40 seconds: 2,994 billed minutes a week for about 1,060 run. Merge them into one 'PR checks' job that downloads the prebuilt chores, threat and cost CLIs (no cargo build), runs each check as a step, and keeps one required status. Saves about 1,900 billed minutes a week; a first step of [phase 2](private-github-phase-2-cheaper-ci.md) and the 'small needs: chains fold into one binary call' of [no idle steps](private-github-no-idle-steps.md) ([CI minutes](../docs/research/2026-12-ci-minutes.md)).
