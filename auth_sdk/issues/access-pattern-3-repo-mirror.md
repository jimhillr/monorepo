---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "One access pattern / Phase 3: sealed mirror in the repo"
order: 30
added: 2026-12-09
---

A daily dev-plane workflow, with a read-only D1 token minted per run, reads each app's `<tenant>_appointments` and writes them as sealed files, `<project>/authz/appointed/<relation>/<handle>.sealed`, with the app's public recipient (X-Wing, `chores authz seal`), opening one generated PR when anything changed; plus a restore command that rebuilds the table from the mirror with the app's opening key. The live check never reads the mirror. Document the workflow in `standards/docs/scheduled-tasks/` if it is an agent task (no hidden crons). Design: [auth_sdk decision 0002](../docs/decisions/0002-one-admin-appoints-access-levels.md) item 9.
