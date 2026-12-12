---
id: HUM-Z3G2
added: 2026-12-12
unblocks: per-project deploy tokens (iam decision 0002); then retiring the shared jimhillr-deploy token
runbook: standards/docs/runbooks/make-project-deploy-tokens.md
---

## Requirement

After the PR that declares one deploy token per project lands, approve the github stack apply that Infra Apply starts on main (it makes the 13 deploy-<project> environments, main only), then approve an Infra Mint run (Run workflow on main). The mint makes each project's token, checks it reaches its own Workers and Pages projects and not another project's Worker, and stores it in that project's environment. Then tell the thread; an agent opens the PR that switches the deploy jobs over.

## Why it can't be automated

Both runs are credential changes (decision 0010): they apply only in infra-credentials after Jim approves them, and agents never approve a credential change (AGENTS.md).

## Runbook

[Make one Cloudflare deploy token per project](../../standards/docs/runbooks/make-project-deploy-tokens.md)
