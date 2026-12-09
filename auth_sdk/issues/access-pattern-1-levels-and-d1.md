---
kind: todo
priority: priority
tags: [agent-generated]
epic: "One access pattern / Phase 1: levels and D1 store"
order: 10
added: 2026-12-09
---

In `auth_sdk/authz`: a `levels` feature that parses `<project>/authz/levels.toml` and adds the `Appointments` logic (access requests, appoint, change level, remove, history, merging appointed rows with the sealed admin into one `Authorizer`) behind a storage trait, and a `d1` feature with the D1 store (`<tenant>_access_requests`, `<tenant>_appointments`, `<tenant>_access_history` with append-only triggers and a SHA-256 hash chain, each change and its history row in one batch). Add AUZ-006 (main type has `relation admin: user` and `permission appoint = admin`), AUZ-007 (every level is a user relation, never `admin`) and AUZ-008 (sealed grants only under `grants/admin/`) to `chores authz check`. Tests: fail closed on no row, D1 error or unknown relation; the admin still passes from the secret; history can't be edited; the chain check finds an edited row. Design: [auth_sdk decision 0002](../docs/decisions/0002-one-admin-appoints-access-levels.md) items 2 to 6.
