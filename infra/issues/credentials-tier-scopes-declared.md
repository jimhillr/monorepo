---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

Follow-up to phase 0 of [secrets decision 0004](../../secrets/docs/decisions/0004-mint-and-approve-in-pane.md): the credentials-tier apply still hard-codes its permissions in [scripts/tofu.sh](../scripts/tofu.sh) (the ephemeral Cloudflare token's groups in `cf_mint_ephemeral_token` and `AUTH0_CREDENTIALS_SCOPES`). Declare them in [docs/secrets.toml](../docs/secrets.toml) as the bootstrap credentials' scopes, have tofu.sh read them through an `infra` subcommand, and extend `infra scopes --check` to the credential-change types (auth0_role, auth0_action, Access apps, the github stack's writes), so a credentials-tier apply can't fail for a missing scope either. Done when a test fixture with an Access app and no Access write group on the credentials tier fails the check.
