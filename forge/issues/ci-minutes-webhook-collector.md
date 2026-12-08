---
kind: todo
priority: backlog
tags: [agent-generated]
epic: CI minutes
order: 90
added: 2026-12-06
---

`chores forge minutes` reads one API call per run (700 a day on GitHub, inside the job token's 1,000 an hour but not at 5x), and GitLab rate-limits the reads hard. Collect job timings from the forges' own events instead: GitHub `workflow_job` and GitLab job webhooks into a small Worker that writes Analytics Engine rows (forge, workflow, job, seconds, runner, conclusion), and let `chores forge minutes` read those, with each step's start and end so [no idle steps](private-github-no-idle-steps.md) can measure idle time per step. Free on Workers Free up to 100,000 events a day; pane can chart the trend ([CI minutes](../docs/research/2026-12-ci-minutes.md)).
