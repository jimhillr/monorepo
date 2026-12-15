---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-15
---

Management and guardian sign-ins have no second factor since 2026-12-15. Auth0 Free includes no MFA factor: Enterprise MFA meters WebAuthn and email or SMS codes, and Pro MFA meters authenticator-app codes. So `infra/src/stacks/auth0_mfa.rs` turned every factor off, the MFA Action asks for none (`MFA_ON = false`), and the infra guard (IAC-003) fails any plan that turns one back on. That leaves auth_sdk decision 0001 item 1 and sparkhill decision 0006 item 4 ("Keep MFA, 60-minute cap") unmet.

Jim, 2026-12-15, chose on a card: "Check passkeys on Free first". Passkeys are a sign-in method of the database connection, not an MFA factor. Jim checked on 2026-12-15: "It appears passkeys are free." Third-party pricing summaries agree. The order is:

1. Done 2026-12-15: every app signs in through `account.jimhillr.com`, so a passkey is made for our own domain (a passkey only works on the domain that made it).
2. Bring the `Username-Password-Authentication` connection into the `auth0` stack: an `auth0_connection` binding in `infra/terrars_auth0.json`, imported, with no secret in state.
3. Turn on its passkey authentication method, with identifier-first Universal Login, and add a guard test that no paid factor comes with it.
4. Amend auth_sdk 0001 item 1 and sparkhill 0006 item 4 to "a passkey, or the password plus the 60-minute cap until someone has enrolled one", and update the user guides.
