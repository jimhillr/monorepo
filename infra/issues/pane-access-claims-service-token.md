---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Work prioritization / Phase 2b: agent assignment"
order: 30
added: 2026-12-07
---

Let the jimhillr-claims-agents Access service token into pane's Access application ([pane decision 0002](../../pane/docs/decisions/0002-claims-api.md)): add a service-auth policy (decision non_identity, include the token by its ID from a TF variable, never its secret) to the pane app in infra/src/stacks/cloudflare.rs. It is a credential change (decision 0010), so it applies only after Jim approves the infra-credentials run. Needs [the human task](../../issues/human/pane-claims-service-token.md) first. pane's Worker already lets the token use only /api/claims/.
