---
kind: todo
priority: priority
tags: [agent-generated]
epic: Incident 2026-11-28 github-suspension
order: 40
added: 2026-11-29
---

Incident: [2026-11-28 GitHub suspension](../../../operate/docs/incidents/2026-11-28-github-suspension.md). The suspension was noticed only because agent calls started failing. Make it a rule in the forge client (forge-phase-1-forge-client.md) and the agent skills: on a suspension message, a revoked or expired token, a quota error such as ci_quota_exceeded, or a rate-limit answer from any host, stop all writes to that host, write nothing more, and declare an incident under operate decision 0001 (runbook step 1). Add a conformance case that feeds each refusal and expects the stop.
