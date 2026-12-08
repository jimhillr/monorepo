---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Grants in the repo / Phase 5: retire Auth0 roles"
order: 50
added: 2026-12-07
---

Once cookbook no longer reads the manage:cookbook claim: change the require-mfa-for-managers Action to require MFA when a sign-in requests a management API audience (event.resource_server), drop the role, permission and role-permission resources and RBAC flags from the auth0 stack with removed blocks, and retire them in standards/resources.toml (needs-human, Jim deletes them in Auth0). Design: [auth_sdk decision 0001](../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md) item 1.
