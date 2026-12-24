---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-15
---

On or after 2026-12-22, delete the retired verify-email pieces in Auth0. They have been unused since Jim chose Auth0-native email verification on 2026-12-15: the Post-Login Action now ends an unverified sign-in with a plain message and no longer renders the form.

Until then Auth0 still holds the old code check in `verify_email_check`: setting its actions to `[]` never emptied it, because the provider (1.63.0) drops an empty list from its request (found 2026-12-24).

- `infra/src/stacks/auth0_verify_email.rs`, which holds the form `verify_email`, the Flows `verify_email_send` and `verify_email_check`, and the vault connection `verify_email`. Remove the file and its call in `auth0.rs`.
- The vault connection isn't in `DELETABLE_TYPES`, so add it for this one delete, or delete it with the guard's documented override.
- The `auth0-verify-email` credential in `infra/docs/secrets.toml`, with its mint kind `auth0-flow-connection` if nothing else uses it, its rotation row in `standards/docs/secret-rotation.md`, and its runbook `standards/docs/runbooks/auth0-verify-email.md`. Infra Mint must also delete the Auth0 app `jimhillr-verify-email`.
- The forms, flows and vault-connection scopes added for it in `infra/src/scopes.rs`, `infra/docs/secrets.toml`, `infra/scripts/tofu.sh` and the bootstrap runbook, if nothing else uses them.

Add `[[retired]]` entries in `standards/resources.toml` (retired 2026-12-15, delete_after 2026-12-22), list every delete in the PR's Attention, and add the `iac-delete` label.
