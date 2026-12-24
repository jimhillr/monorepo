---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "A better first sign-in (auth_sdk 0009)"
order: 70
added: 2026-12-24
---

Try confirming the email with a one-time code on the sign-up page, item 12 of [auth_sdk decision 0009](../../auth_sdk/docs/decisions/0009-first-sign-in-says-what-happened.md).

- Auth0's "verify on sign-up" needs Flexible Identifiers (the connection's `attributes`) on `Username-Password-Authentication` ([`auth0_passkeys.rs`](../src/stacks/auth0_passkeys.rs)). Auth0 warns this can break a live connection, replaces a connection's options wholesale, and on 2026-12-19 this connection refused email one-time codes for signing in on the Free plan. So try it first on a second, throwaway database connection made by IaC and used by no app.
- Record: does the Free plan accept it, what a person sees, does a passkey sign-up still work, is `email_verified` true from the first sign-in, what the form says for an address already in use.
- If it works, write the result into the decision and open a to-do to switch the real connection, with the way back (an update whose options leave out `attributes`). If it doesn't, write why and delete this file.
- Delete the throwaway connection in the same pull request series (`iac-delete`).
