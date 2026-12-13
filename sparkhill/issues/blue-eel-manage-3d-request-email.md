---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel management app / Phase 3d: Requests with a verified email"
order: 36
added: 2026-12-13
---

Once [the verified-email claim](../../auth_sdk/issues/access-ui-verified-email.md) lands, pass `user.email` instead of `None` to `server::handle_request` in [the Worker's `api.rs`](../blue_eel_manage_worker/src/api.rs) (`Route::AccessRequest`), call `server::signed_in` on `/api/me` for appointees so their row keeps their current email, and flip the tests that expect "ask the admin directly" (`api.rs`, `tests/e2e.rs`) to record a request and let the admin approve it end to end. Until then the **Request access** button answers that the sign-in has no verified email, so the admin can only appoint someone who asked once the claim exists. Update the [guide](../docs/user/management-app.md) and the `/api/access/request` endpoint note in [the threat model](../docs/threat.toml).
