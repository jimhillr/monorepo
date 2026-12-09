---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Cedar engine / Phase 2: cedar feature and Cookbook"
order: 20
added: 2026-12-09
---

Add a `cedar` Cargo feature to `auth_sdk_authz` behind the same `check` API; Cookbook's `authz/` gets `policies.cedar` and `schema.cedarschema` (with the `only-admin-appoints` forbid) in place of `schema.zed`, `levels.toml` stays; `chores authz check` validates Cedar policies in strict mode and fails a policy set without the forbid; the Worker builds the admin entity only from the sealed grant and refuses D1 rows naming `admin`. Record the PERF-701 exception in `standards/perf.toml` if the Worker passes 1 MB. Needs phase 1. Design: [auth_sdk decision 0003](../docs/decisions/0003-cedar-spike.md) items 1 to 4.
