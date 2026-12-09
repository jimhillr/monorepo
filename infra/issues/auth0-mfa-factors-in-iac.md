---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Manage the Auth0 tenant MFA factors (One-time Password and WebAuthn on, SMS and paid factors off, tenant policy Never) with the auth0_guardian resource in the auth0 stack, so step 5 of [assign-cookbook-manager-role](../../standards/docs/runbooks/assign-cookbook-manager-role.md) is IaC instead of a dashboard setting (decision 0007). Needs the auth0_guardian bindings generated in infra/src/tfschema/auth0 with the pinned terrars version, and read:guardian_factors / update:guardian_factors scopes on the bootstrap infra-credentials app (a credential change, so Jim approves).
