---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Resources inventory / Phase 4: more of what exists"
order: 30
added: 2026-12-07
---

Show every scheduled process on the [Resources page](../web/src/resources.rs): the inventory `chores schedules` prints (workflow crons, Worker Cron Triggers, Dependabot, agent scheduled tasks from [standards/docs/scheduled-tasks/](../../standards/docs/scheduled-tasks/README.md)), with each one's owner and schedule. Move the inventory's readers into a library both `chores` and `pane_snapshot` can use, or have the snapshot read the same front matter, so there is one parser.
