---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Incident 2026-12-05 auto-merge-bypassed-gate
order: 70
added: 2026-12-05
---

Incident: [2026-12-05 auto-merge bypassed the gate](../incidents/2026-12-05-auto-merge-bypassed-gate.md).

The gate was stopped for about 44 minutes before anyone noticed and about an hour before an incident was declared, and then only because Jim asked. A gate stop is delivery stopped on every forge, which decision 0001 already calls SEV2, but no thread watches for it. Add to the incident response runbook and decision 0001: a gate stop that holds an approved PR for 15 minutes is a SEV2, declared by whoever sees it first (the stop page from forge-gate-stop-pages-jim names the thread that owns the gate as commander), with the record opened from the template right away. Done when the runbook says so and the next stop drill opens a record within 15 minutes.
