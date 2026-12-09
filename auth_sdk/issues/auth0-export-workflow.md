---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Auth0 exit path
order: 20
added: 2026-12-09
---

Build the Auth0 user export as a `workflow_dispatch` workflow (or a `chores` command it calls) by the [export runbook](../docs/runbooks/auth0-user-export.md): start a `/api/v2/jobs/users-exports` job (format json) with a Management API token minted per run with only `read:users`, poll it, download the file, and hand it to an import step as a 1-day, encrypted artifact that is never committed or logged. Gate it behind an environment Jim approves, because it reads every user's personal data. First run: test accounts only, as the drill in [decision 0004](../docs/decisions/0004-backup-sign-in-vendor.md)'s migration plan. Add its scheduled-task doc if it ever runs on a schedule.
