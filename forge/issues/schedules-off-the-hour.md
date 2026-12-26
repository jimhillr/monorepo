---
kind: fix
priority: backlog
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 150
added: 2026-12-20
---

Three scheduled workflows start at minute 0 (`all-free-tier-usage` 07:00, `nightly-ci` 10:00, `all-security-scans` 15:00). GitHub: "High load times include the start of every hour. If the load is sufficiently high enough, some queued jobs may be dropped" ([GitHub's documented limits](../docs/research/2026-12-github-limits.md)). Move `nightly-ci` to an odd minute such as 17 or 43; leave the other two, whose workflows are moving to the job engine ([usage](../../operate/issues/jobs-free-tier-usage.md), [scans](../../operate/issues/jobs-security-scans.md)). Then add a check to `chores` that fails a `cron:` whose minute field is 0. The lasting answer is our own job engine (Jim, 2026-12-14), which this doesn't replace. Workflow files are Jim-only paths.

Cost now, at 5x and at 100x: none.
