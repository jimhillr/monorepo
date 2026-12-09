---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Auth0 exit path
order: 50
added: 2026-12-09
---

Decide whether to keep Auth0's hosted login page (Universal Login, used since cahokia's first sign-in in June 2025, [fcc564d7](https://github.com/jimhillr/monorepo/commit/fcc564d72701220bb8e50bd997429bd152b93f0c)) or build our own login page. Jim, 2026-12-09: "I think we should seriously consider not using universal login, but let's backlog that tech decision for another time." Compare: a hosted page on our own name ([own-sign-in-domain](own-sign-in-domain.md)), Auth0's custom-page options (Advanced Customizations or a custom page template), and our own page on our origin calling the vendor's APIs (embedded login). Weigh user trust first: where passwords are typed, phishing resistance, passkeys and MFA (WebAuthn needs the page on the passkey's domain), Auth0's guidance against embedded login and its cross-origin limits, how each choice changes the cost of a move to the backup vendor ([decision 0004](../docs/decisions/0004-backup-sign-in-vendor.md)), the free-plan limits, and effort now, at 5x and at 100x. Deliver a proposed auth_sdk decision; no live change before Jim accepts it.
