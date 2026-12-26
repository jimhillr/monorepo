---
id: HUM-Q64Z
project: secrets
added: 2026-12-16
unblocks: "Switching SECRETS in chores/src/creds.rs to https://secrets.jimhillr.com and setting workers_dev = false on secrets/service (secrets/issues/workers-dev-off-secrets-host.md)"
runbook: standards/docs/runbooks/secrets-custom-domain-allowlist.md
---

## Requirement

Add `secrets.jimhillr.com` to the allowed hosts of both the Claude `jimhillr` cloud environment (and its `X-Jimhillr-Agent-Key` network secret) and the Antigravity environment, keeping `jimhillr-secrets.jim-hill-r.workers.dev` allowed until `chores/src/creds.rs` switches over.

## Why it can't be automated

Cloud environment network allow-lists and network secrets live only in the Claude and Antigravity web settings UIs, and no IaC provider or API lets an agent edit them.

## Runbook

[Allow secrets.jimhillr.com in Claude and Antigravity environments](../../standards/docs/runbooks/secrets-custom-domain-allowlist.md)
