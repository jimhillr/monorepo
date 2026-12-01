---
kind: todo
priority: priority
tags: [agent-generated]
epic: Incident 2026-11-28 github-suspension
order: 10
added: 2026-11-29
---

Incident: [2026-11-28 GitHub suspension](../operate/docs/incidents/2026-11-28-github-suspension.md). Jim set hard write budgets on 2026-11-28 15:26 UTC (at most 5 threads touching a host at once, 20 new PRs a day, 150 writes an hour per account, full stop on any rate-limit answer), but they live only in project memory. Add them to AGENTS.md as a rule with its source, and rewrite the rules they replace: the credit-window bursts (decision 0013, turned off at 15:27 UTC) and the keep-5-threads floor now give way to the budgets. Also say that failover to another host is only for a host that is down or blocked, never because a budget ran out (forge decision 0001).
