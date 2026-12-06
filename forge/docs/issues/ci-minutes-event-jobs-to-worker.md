---
kind: todo
priority: backlog
tags: [agent-generated]
epic: CI minutes
order: 30
added: 2026-12-06
---

Human review (1,304 runs a week on every PR event), PR summary (497), Pull request closed cleanup (128) and All Auto Review (every 15 minutes) are jobs that only read a PR and set a label, a comment or delete caches, billed a minute each, about 1,900 billed minutes a week. Move them to the forge webhook Worker (the reviewer Worker's pattern): the same rules from the base branch, run on the pull_request and pull_request_review events, no runner and no polling. Keep each forge behind the forge port so GitLab merge request events work the same ([CI minutes](../research/2026-12-ci-minutes.md)).
