---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Flags and personas / Phase 1b: browser reader"
order: 15
added: 2026-12-14
---

The last part of phase 1 of [decision 0007](../docs/decisions/0007-per-user-flags-and-personas.md) item 2: a browser reader for apps rendered in the browser (Dioxus), so they ask `GET /v1/flags` on `api.<product>` once per session with the signed-in token and get the same answer the edge gets. Phase 1 built the library in [`auth_sdk_authz::flags`](../authz/README.md#flags-and-personas): declarations, store, resolver, personas, the narrowing, the `sample` rule and `flags::api::body` for the API Worker. Add a small wasm32 module (in `auth_sdk`, beside `web`) that reads the answer into the same choices, holds it for the session, falls back to the code defaults on any error, and is compiled out entirely when the app declares no flags (a build-time list from `authz/flags.toml`), so a flagless app makes zero calls, as standards decision 0018 amendment 2026-12-13 item 4 requires. It replaces edge flags phase 4. Tests for the parse, the fallback and the zero-flags build. $0, about half a session.
