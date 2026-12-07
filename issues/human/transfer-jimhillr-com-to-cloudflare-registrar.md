---
added: 2026-12-07
unblocks: infra/issues/registrar-check.md
runbook: standards/docs/runbooks/transfer-jimhillr-com-to-cloudflare-registrar.md
---

## Requirement

Transfer the jimhillr.com registration from AWS (Route 53 Domains) to Cloudflare Registrar in the Cloudflare account that holds the jimhillr-* projects, with auto-renew and the transfer lock on, then delete the Route 53 hosted zone. Do it only after Jim accepts infra decision 0001 (infra/docs/decisions/0001-domain-registrar.md) and the jimhillr.com zone is Active on Cloudflare (issues/human/move-jimhillr-com-dns-to-cloudflare.md). Takes AWS out of the project entirely.

## Why it can't be automated

A transfer needs the auth code from Jim's AWS account and a payment from his Cloudflare account; agents never hold a credential that can move or pay for a domain.

## Runbook

[Transfer jimhillr.com from AWS to Cloudflare Registrar](../../standards/docs/runbooks/transfer-jimhillr-com-to-cloudflare-registrar.md)
