---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

COOK-T5 in `docs/threat.toml` says a post-login Action makes the curators use multi-factor sign-in, but `require-mfa-for-managers` in `infra/out/auth0/main.tf.json` has `MFA_ON = false` and the tenant's Guardian policy is `never` (paid factors were switched off on the free plan, `infra/src/stacks/auth0_mfa.rs`). Today no curator can sign in (`CLIENT_ID` is empty in `manage/src/main.rs`), so nobody is exposed yet, but folding the management app into Cookbook ([one-app-with-authz](one-app-with-authz.md)) would open the curator pages, and later its content writes, to a password alone. Do two things: make COOK-T5 say what is true now (MFA off; what does protect the API), and add to `one-app-with-authz.md` that turning the curator pages on waits for a free second factor or passkey-only sign-in for the `cookbook-manager` role ([second-factor-on-auth0-free](../../auth_sdk/issues/second-factor-on-auth0-free.md)), or for Jim to accept password-only curator sign-in in writing. Also list the verified email the `verified-email-for-managers` Action now puts in management tokens: the `/api/me` endpoint's notes say "the curator's Auth0 subject only". $0. Found by the [risk audit 2026-12-19](../docs/audits/2026-12-19-cookbook-risk.md).
