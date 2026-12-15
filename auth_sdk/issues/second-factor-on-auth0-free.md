---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-15
---

Management and guardian sign-ins have no second factor since 2026-12-15: Auth0 Free includes no MFA factor (Enterprise MFA meters WebAuthn and email or SMS codes, Pro MFA meters authenticator-app codes), so `infra/src/stacks/auth0_mfa.rs` turned every factor off and the MFA Action asks for none (`MFA_ON = false`), and the infra guard (IAC-003) fails any plan that turns one back on. That leaves auth_sdk decision 0001 item 1 and sparkhill decision 0006 item 4 ("Keep MFA, 60-minute cap") unmet. Jim chooses the replacement: a free stronger sign-in (such as passkeys as the first factor, if Auth0 Free includes them), staying on password plus the 60-minute cap, or a paid Auth0 plan within a budget (cost decision 0002). Then amend both decisions and the user guides to match.
