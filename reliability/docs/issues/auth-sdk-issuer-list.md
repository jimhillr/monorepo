---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "reliability / Phase 5: ports"
order: 10
added: 2026-11-29
---

Make auth_sdk trust a list of OIDC issuers instead of one (row 7 of reliability/docs/vendors.md), and write a plan for each product keeping its own user id with every issuer's `sub` linked to it by verified email, so decision 0018's modes and tenant-scoped data stop being keyed by Auth0's `sub`. Worth doing while there are few users.
