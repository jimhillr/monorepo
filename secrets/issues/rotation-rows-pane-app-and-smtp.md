---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-23
---

[secret-rotation.md](../../standards/docs/secret-rotation.md) wants a row for every long-lived secret, added in the PR that brings it in ([AGENTS.md](../AGENTS.md)). Two have none: `PANE_APP_KEY` (private key of the `jimhillr-pane-app` GitHub App, Contents and Pull requests write, a Worker secret on `jimhillr-pane`; [runbook](../../standards/docs/runbooks/make-pane-github-app.md)) and the `jimhillr-auth0-email` Cloudflare token (Email Sending Write, held only by Auth0's email provider, made each quarter by Infra Mint; [runbook](../../standards/docs/runbooks/auth0-email-provider.md)). Add both. The runbook says the `pane-github-app` check in [settings.toml](../../standards/settings.toml) covers the yearly key rotation, but the check asks nothing about the key's age: make it ask for exactly one key made within 365 days, as `rotate-github-agt-app-key` does. In the same edit, the `jimhillr-deploy` row says "repository", while [infra/docs/secrets.toml](../../infra/docs/secrets.toml) puts it in `production` and `infra`. Other missing rows are in [rotation-table-missing-live-secrets](../docs/issues/rotation-table-missing-live-secrets.md). [report](../docs/audits/2026-12-23-secrets-decision-drift.md#3-two-live-credentials-have-no-rotation-row).
