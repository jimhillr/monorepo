---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-06
---

SCH-002 (agent scheduled tasks) and SCH-003 (Cloudflare Worker crons) only run when an agent remembers to export the live list ([standards/docs/scheduled-tasks/README.md](../docs/scheduled-tasks/README.md)). Run SCH-003 on a schedule instead: a weekly job on the [job engine](../../operate/job_engine/README.md) (not a step in `infra-drift.yml`, which is [moving there](../../operate/issues/jobs-infra-drift.md)) that fetches the Worker schedules itself with a read-only Cloudflare token (Workers Scripts: Read), checks them as `chores schedules --live-workers` does and goes red on a hidden cron. The Claude task list isn't reachable from CI, so SCH-002 stays with agents; have the weekly human issues digest or the credit pacer run it.
