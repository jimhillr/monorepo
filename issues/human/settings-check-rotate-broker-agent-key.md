---
id: HUM-9441
added: 2026-12-29
unblocks: "an up-to-date check of rotate-broker-agent-key in standards/settings.toml"
runbook: standards/docs/runbooks/settings-check.md
---

## Requirement

Check rotate-broker-agent-key: AGENT_KEY was made within the last 365 days, the Worker secret and the cloud environment's JIMHILLR_AGENT_KEY hold the same value, and nothing else holds it (forge/docs/runbooks/github-apps.md) (Cloudflare: Cloudflare > Workers > jimhillr-secrets > Settings > Variables and Secrets, and the Claude cloud environment's JIMHILLR_AGENT_KEY). Reply ok or what is wrong. (Periodic, every 365d. Never checked. Covers SECR-013.)

## Why it can't be automated

This setting is made by hand in Cloudflare (Cloudflare > Workers > jimhillr-secrets > Settings > Variables and Secrets, and the Claude cloud environment's JIMHILLR_AGENT_KEY), and no file in the repo or API an agent can reach holds it, so only a person can look at it.

## Runbook

[Answer a settings check](../../standards/docs/runbooks/settings-check.md)
