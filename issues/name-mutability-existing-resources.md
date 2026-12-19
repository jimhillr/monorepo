---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Every name can change / Phase 4: existing resources"
order: 40
added: 2026-12-19
---

Move today's fixed-name resources to resource IDs (NAM-207 in [standards/docs/name-mutability.md](../standards/docs/name-mutability.md)), one resource per PR, shrinking `standards/fixed-names.toml` from the audit phase each time. Start with the four D1 databases (`jimhillr-bear-down`, `jimhillr-blue-eel`, `jimhillr-gate`, `jimhillr-tofu-state`): a new `jimhillr-db-p1-<id>` database by IaC, a copy of the data with a short write pause, the binding switched, the old one retired. Each move follows [infra decision 0003](../infra/docs/decisions/0003-when-iac-may-delete.md): no data lost, and Jim approves any downtime past 15 minutes. Do `jimhillr-tofu-state` last and only with Jim, since it holds OpenTofu state. Workers and Pages projects wait for the vendor check phase; their people-facing hosts stay the same throughout.
