---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2027-01-01
---

Every page load asks Auth0 how to sign in there (OIDC discovery, `use_sign_in_provider` in `web/src/account.rs`), though only a visitor who presses Sign in needs the answer. Ask on the press, or when the address is Auth0's answer to a sign-in, as Cookbook does in `cookbook/web/src/auth.rs` (PR 2521). The Sign in button then works from the first moment, and the `@network` tests in `tests/auth-config.spec.ts` check the press instead of the load.
