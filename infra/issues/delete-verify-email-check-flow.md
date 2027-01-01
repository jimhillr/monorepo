---
kind: todo
priority: polish
tags: [agent-generated]
added: 2026-12-31
---

Take away what only the retired email check needed, once Infra Apply has deleted its form, two Flows and vault connection. They must stay until then: a plan can't delete what its credential can't read.

- The `read:`, `create:`, `update:` and `delete:` scopes for `forms`, `flows` and `flows_vault_connections` in [docs/secrets.toml](../docs/secrets.toml), [src/scopes.rs](../src/scopes.rs), [scripts/tofu.sh](../scripts/tofu.sh) (with [its test](../tests/tofu_sh.test.sh)) and the [bootstrap runbook](../../standards/docs/runbooks/infra-credentials-environment.md). Infra Mint narrows `infra-read` itself.
- `auth0_form`, `auth0_flow` and `auth0_flow_vault_connection` in the lists of [src/guard.rs](../src/guard.rs).
- The `[[retired_app]]` entry in `docs/secrets.toml`, once a run has deleted the application, and the `deleted` dates in [resources.toml](../../standards/resources.toml).
