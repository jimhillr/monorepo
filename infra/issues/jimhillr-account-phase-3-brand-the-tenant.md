---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "jimhillr account / Phase 3: brand the hosted page"
order: 30
added: 2026-11-28
---

After phase 2, set the tenant's friendly name `jimhillr` (the logo, colors and page template are in `src/stacks/auth0_branding.rs` since 2026-12-12), the New Universal Login prompt, the custom text for `login`, `login-id`, `login-password` and `signup`, client display names `Cookbook` and `Cahokia`, and the same connections for every client with sign-in, with a test that fails a client missing one. The apply is a credential change: label the PR `credential-change` and ask Jim to approve the run in `infra-credentials`. Words: [plan](../../standards/docs/plans/2026-11-jimhillr-account.md#words).
