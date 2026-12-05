---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Propose an amendment to [decision 0018](../standards/docs/decisions/0018-feature-flags.md) before feature flags phase 1 starts: today it builds one central `jimhillr-flags` Worker and D1 that every product's `/api/modes` call is forwarded to, and its `users` table holds every product's end users' emails. That breaks planes rules 1 to 3 (`standards/docs/planes.md`) and decision 0020 item 1 ("No product's requests or data pass through ... a central service"). Keep the app-manager design; make `flags` a library, have each product's own Worker serve `/api/modes` and `/api/manage/*`, and store modes, settings, users and history as the product's tenant in `jimhillr-products` through `tenant_store` (decision 0021). Rewrite the four feature-flags phase issues to match. Needs Jim's approval as a change to an accepted decision; give each option's cost (both $0, D1 slots used) and build effort. Found by the [planes actor](../standards/docs/audits/2026-11-29-planes-decision-drift.md#1-decision-0018-puts-a-central-shared-service-in-every-products-request-path).
