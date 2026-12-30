---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 1: the app, on Linux"
order: 36
added: 2026-12-29
---

Turn on sign-in in the native app: everything but its Auth0 client ID has landed. Once Infra Apply has made `blue_eel_native` (a credential run Jim approves), read the ID from the auth0 stack's output `blue_eel_native_client_id` (`chores creds runs --run <id> --plan`; it is public, not a secret), set `CLIENT_ID` in `blue_eel/src/native/sign_in.rs`, and add it to `clients` in `PRODUCTS` in `auth_sdk/account_worker/wrangler.toml`, without which **Delete my account** in the app is refused. Check in the run's plan that the application has no secret (`token_endpoint_auth_method` none). Then sign in once on the real tenant and see three things a pretend one can't show: whether Auth0 asks for consent on a `127.0.0.1` address, that the browser ends on the page that says to go back to the app, and that it no longer has an Auth0 session. Jim does that sign-in; no agent signs in as him. Correct the README's "Not working yet" in the same change.
