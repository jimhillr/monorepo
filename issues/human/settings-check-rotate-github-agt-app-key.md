---
id: HUM-09V0
added: 2026-12-29
unblocks: "an up-to-date check of rotate-github-agt-app-key in standards/settings.toml"
runbook: standards/docs/runbooks/settings-check.md
---

## Requirement

Check rotate-github-agt-app-key: The jimhillr-agt-app App has exactly one private key, made within the last 365 days, secret management's Worker secret GITHUB_APP_KEY holds it, and the App has only Contents, Pull requests and Issues write plus reads, installed only on jimhillr/monorepo (forge/docs/runbooks/github-apps.md) (GitHub: github.com > Settings > Developer settings > GitHub Apps > jimhillr-agt-app > Private keys, and Cloudflare > Workers > jimhillr-secrets > Settings > Variables and Secrets). Reply ok or what is wrong. (Periodic, every 365d. Never checked. Covers SECR-013.)

## Why it can't be automated

This setting is made by hand in GitHub (github.com > Settings > Developer settings > GitHub Apps > jimhillr-agt-app > Private keys, and Cloudflare > Workers > jimhillr-secrets > Settings > Variables and Secrets), and no file in the repo or API an agent can reach holds it, so only a person can look at it.

## Runbook

[Answer a settings check](../../standards/docs/runbooks/settings-check.md)
