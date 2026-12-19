---
id: HUM-Q64Z
added: 2026-12-16
unblocks: "Switching BROKER in chores/src/creds.rs to https://secrets.jimhillr.com and setting workers_dev = false on secrets/broker (secrets/issues/workers-dev-off-broker-host.md)"
runbook: standards/docs/runbooks/broker-custom-domain-allowlist.md
---

## Requirement

Add `secrets.jimhillr.com` to the allowed hosts of both the Claude `jimhillr` cloud environment (and its `X-Jimhillr-Agent-Key` network secret) and the Antigravity environment, keeping `jimhillr-secrets.jim-hill-r.workers.dev` allowed until `chores/src/creds.rs` switches over.

## Why it can't be automated

Cloud environment network allow-lists and network secrets live only in the Claude and Antigravity web settings UIs, and no IaC provider or API lets an agent edit them.

## Runbook

[Allow secrets.jimhillr.com in Claude and Antigravity environments](../../standards/docs/runbooks/broker-custom-domain-allowlist.md)
