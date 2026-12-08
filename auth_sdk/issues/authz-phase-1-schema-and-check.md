---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Grants in the repo / Phase 1: schema and check"
order: 10
added: 2026-12-07
---

Add `auth_sdk::authz`: parse the SpiceDB schema subset (definition, relation, permission with +) and SpiceDB-syntax relationships, and answer check(subject, permission, resource). Unit tests run every schema's examples; it compiles for wasm32 so Workers can use it. Design: [auth_sdk decision 0001](../docs/decisions/0001-roles-in-the-repo-sealed-grants.md) items 2 and 7.
