---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-06
---

GitLab pipeline schedules are set in GitLab's project settings, not in the repo, so `chores schedules` can't see them and SCH-002 has no GitLab equivalent: a schedule on gitlab.com/jim.hill.r/monorepo or the forge-ci project would be a hidden cron (Jim, 2026-12-01). Add `chores schedules --live-gitlab <export>` that reads the JSON of GitLab's `GET /projects/:id/pipeline_schedules` for each project and fails on an active schedule no repo doc names, the way --live does for agent tasks (rules in [standards/docs/scheduled-tasks/README.md](../docs/scheduled-tasks/README.md)). Run it once against both GitLab projects and record any schedule found.
