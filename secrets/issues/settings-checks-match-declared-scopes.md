---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Three checks in [settings.toml](../../standards/settings.toml) would fail, or be answered wrongly, because their scope lists fell behind the declarations. `auth0-infra-apps` says `infra-read` has only 9 scopes; [infra/docs/secrets.toml](../../infra/docs/secrets.toml) declares 14 (it adds `read:forms`, `read:flows`, `read:flows_vault_connections`, `read:connections` and `read:prompts`). `cloudflare-infra-token-scopes` leaves out Workers R2 Storage Read and Write, declared 2026-12-23. `rotate-github-agt-app-key` says the App writes only Contents, Pull requests and Issues, but the relay asks for `workflows: write` too (`relay_token_request` in [github.rs](../service/src/github.rs)). [Decision 0004](../docs/decisions/0004-mint-and-approve-in-pane.md) makes the declarations the source, so point the first two at the file instead of copying lists, and add Workflows to the third. [report](../docs/audits/2026-12-23-secrets-decision-drift.md#4-three-settings-checks-disagree-with-the-declared-scopes).
