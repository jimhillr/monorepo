---
added: 2026-12-07
unblocks: agents claiming projects through pane's claims API
runbook: standards/docs/runbooks/pane-claims-service-token.md
---

## Requirement

In the Cloudflare Zero Trust dashboard, create an Access service token named jimhillr-claims-agents, then set its client ID as the ACCESS_ALLOWED_SERVICES var on the jimhillr-pane Worker and its client ID and secret as the PANE_CLIENT_ID and PANE_CLIENT_SECRET secrets on the jimhillr-secrets broker. It unblocks agents using pane's claims API (pane decision 0002) through chores claims.

## Why it can't be automated

A service token's secret is shown once at creation, and making it in OpenTofu would put the secret in state, which secrets/AGENTS.md forbids; agents never mint or hold credential-capable secrets outside a session.

## Runbook

[Make the pane claims service token](../../standards/docs/runbooks/pane-claims-service-token.md)
