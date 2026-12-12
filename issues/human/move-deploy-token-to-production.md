---
id: HUM-432E
added: 2026-12-12
unblocks: the sponsor live Stripe key (no branch can deploy a Worker that reads secrets)
runbook: standards/docs/runbooks/move-deploy-token-to-production.md
---

## Requirement

After the PR that limits production to main lands, approve two runs in the infra-credentials environment: the github stack apply that Infra Apply starts on main, then an Infra Mint run with what = cloudflare. Together they limit the production environment to main and move CLOUDFLARE_API_TOKEN out of repository secrets into production and infra, so no branch can deploy.

## Why it can't be automated

Both are credential changes (decision 0010): they apply only in infra-credentials after Jim approves the run, and agents never approve a credential change (AGENTS.md).

## Runbook

[Move the deploy token to the main-only production environment](../../standards/docs/runbooks/move-deploy-token-to-production.md)
