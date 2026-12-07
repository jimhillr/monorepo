---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Work prioritization / Phase 2b: agent assignment"
order: 40
added: 2026-12-07
---

Hand agent sessions the pane claims service token ([pane decision 0002](../../../pane/docs/decisions/0002-claims-api.md)): POST /mint with host pane returns the PANE_CLIENT_ID and PANE_CLIENT_SECRET the broker holds, like the GitLab token, under the same key or session check and hourly cap. Then chores claims (chores/src/claims.rs) gets them through chores creds instead of the JIMHILLR_PANE_CLIENT_ID and JIMHILLR_PANE_CLIENT_SECRET variables. The broker only issues tokens (secrets/AGENTS.md): it never serves or proxies claims.
