---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Grants in the repo / Phase 4: cookbook moves to sealed grants"
order: 40
added: 2026-12-07
---

Add cookbook/authz/schema.zed; a one-off workflow (infra-credentials approval) reads today's cookbook-manager holders from Auth0 and commits them as sealed grants by PR, so nobody types an ID; the deploy writes AUTHZ_RELATIONSHIPS as a Worker secret without printing it; manage_worker checks the manage permission through auth_sdk::authz instead of the manage:cookbook claim and fails closed; the no-access page shows the signed-in person their own account ID; add the AuthZ revoke workflow. Then retire the auth0-cookbook-managers settings check and the assign-cookbook-manager-role runbook. Design: [auth_sdk decision 0001](../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md) items 6, 9 and 10.
