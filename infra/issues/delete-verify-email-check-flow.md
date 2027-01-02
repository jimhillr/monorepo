---
kind: todo
priority: polish
tags: [agent-generated]
added: 2026-12-31
---

Take the last of the retired email check out of [docs/secrets.toml](../docs/secrets.toml), with the next change that needs an Infra Mint run anyway, so Jim has one run to approve and not two:

- `read:forms`, `read:flows` and `read:flows_vault_connections` of `auth0-infra-read`. Infra Mint narrows the app itself.
- The `[[retired_app]]` entry: Infra Mint 53085577558 deleted the application on 2027-01-01.

The bootstrap app `infra-credentials` keeps the scopes it had for forms and flows, since [scripts/tofu.sh](../scripts/tofu.sh) only adds missing ones. Infra Mint can set that grant to the exact list in the same change.
