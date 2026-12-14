---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Flags and personas / Phase 1: library and flags API"
order: 10
added: 2026-12-14
---

Build the flags and personas store as [decision 0007](../docs/decisions/0007-per-user-flags-and-personas.md) items 2, 4 and 6 say. In `auth_sdk` (beside `authz`, reusing `product_db`): the per-app declarations (`flags.toml` with key, description, choices and default; `personas.toml` with key, name, description, flag choices, optional level from `levels.toml` and optional sample set); the `Sql::migration` for `<tenant>_flag_states` (`off`, `on`, `some`), `<tenant>_flag_users` (sub, flag, choice, expires_at, set_by, set_at, why) and the append-only, hash-chained `<tenant>_flag_history`, every change written in one batch with its history row, triggers rejecting history updates and deletes; the resolver (per-user setting, else the state for everyone, else the code default, failing closed to the default, with a turned-on persona's choices first for that person only, ending after 8 hours); the level intersection a persona applies to `Access` checks; and the `sample` row rule (persona sessions read and write only `sample` rows, real sessions never). Serve `GET /v1/flags` for the product's API Worker (access `flags`, API-009) with the 60-second memory cache, and give the `flags` crate's browser reader the one call per session (compiled out when an app declares no flags), which replaces edge flags phase 4. Add `chores personas` with PER rules (a persona names only declared flags, levels and sample sets; later, every persona has a test) and its docs. Tests for each rule, the resolver order, stale writes, the narrowing and the `sample` rule; threat model entries.
