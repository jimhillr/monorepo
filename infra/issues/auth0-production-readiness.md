---
kind: todo
priority: priority
tags: [agent-generated]
epic: Auth0 in production
order: 10
added: 2026-12-12
---

Jim, 2026-12-12: "Our auth0 is still running in dev mode. How do we go live to prod?" Done on 2026-12-12: the tenant name `jimhillr`, and the MFA factors in `src/stacks/auth0_mfa.rs`. The environment tag is Production (Jim, 2026-12-12; dashboard only, [runbook](../../standards/docs/runbooks/auth0-tenant-production-tag.md)). What is left, each as its own PR: (1) **Email provider.** Auth0 says its built-in email is for testing only and rate-limits it, so verification and password-reset emails need our own provider: write an infra decision that prices each option now, at 5x and at 100x (Cloudflare Email Sending first, as an approved vendor), fills the vendor register row, and asks Jim; then `auth0_email_provider` in the stack, with its key minted and declared, never in state. (2) **Social connections:** done. Google and Apple sign-in were on Auth0 developer keys; Jim chose to turn them off rather than register our own OAuth clients, and deleted both connections in the dashboard on 2026-12-12. The tenant has no social connections; adding one later means our own OAuth client, its secret minted and declared under secrets/AGENTS.md and never in state, and the connection in IaC. (3) **Attack protection.** Put `auth0_attack_protection` in the stack with brute-force protection and suspicious-IP throttling on, plus breached-password detection only if the Free plan includes it; a credential change. (4) **Custom domain.** [sign-in-domain-dns-and-template](sign-in-domain-dns-and-template.md); once `account.jimhillr.com` is verified, set the WebAuthn relying party to `jimhillr.com` in `auth0_mfa.rs` so security keys survive leaving Auth0, and tell managers to re-enroll keys made before that. (5) Read the dashboard production checklist (Auth0 "Run Production Check") and add an issue for anything it lists that this file does not.
