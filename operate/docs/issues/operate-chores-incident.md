---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Incident 2026-11-28 github-suspension
order: 50
added: 2026-11-29
---

Incident: [2026-11-28 GitHub suspension](../incidents/2026-11-28-github-suspension.md). Add routine incident commands to chores so tokens go only to the thinking (operate decision 0001 point 8): `chores incident new --slug --severity` writes a record from the template in docs/incidents/README.md, `chores incident log` appends a timeline line with the UTC time, `chores incident status` sets open, mitigated, resolved or closed, and `chores incident list` prints open incidents with their open follow-ups (from the epic name). Audit check: every record has the template sections and every follow-up link exists.
