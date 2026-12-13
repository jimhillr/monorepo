---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-13
---

Last rule of phase 2 of the [product API access plan](../docs/plans/2026-12-product-api-access.md#endpoint-registry-docsapitoml): `cost api-check` reads each product's `docs/api.toml` and holds every endpoint to one access category ([api.md](../docs/api.md), API-001 to API-008), but it can't yet see a Worker route that the file leaves out, or a listed path the Worker doesn't answer. Have each API Worker's build generate its route list from `docs/api.toml` (a Rust table, so the Worker never parses TOML at runtime and can't answer a path with no category), then add API-009 for any route outside that table. Bear Down's live Worker (`bear_down/live/src/routes.rs`) is the first. $0, about 1 session.
