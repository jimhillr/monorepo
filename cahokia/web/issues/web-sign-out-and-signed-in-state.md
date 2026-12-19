---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The web navbar now shows the signed-in person's name and **Sign out** (design_system's `AccountButton`, landed in #1047), and after sign-in the user returns to the page they started on (`return_route` in `web/src/main.rs`), as the user guide says. But nothing checks either: CAHO-003's accept line still covers only the signed-out button and the redirect URL, and `account_state` and `return_route` are `wasm32`-only, so `cargo test` never runs them and no Playwright test signs in. Add a CAHO-003 accept line (for Jim to approve): signed in, the navbar shows the name (never the `sub`) and Sign out, which ends the Auth0 session through `/oidc/logout` and returns to the site root; after sign-in the user is back on the page they left. Move `return_route` out of the `wasm32` gate so it gets unit tests, and add a Playwright test with a stubbed provider. First found by the [risk audit 2026-11-29](../../docs/audits/2026-11-29-cahokia-risk.md); narrowed by the [requirements-reality audit 2026-12-05](../../docs/audits/2026-12-05-cahokia-requirements-reality.md#7-web-sign-in-state-shipped-without-a-requirement-or-test).
