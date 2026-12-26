---
id: HUM-RSPA
project: infra
added: 2026-12-07
unblocks: infra/issues/registrar-stack.md
runbook: standards/docs/runbooks/transfer-jimhillr-com-to-porkbun.md
---

## Requirement

Open a Porkbun account (with a hardware security key), transfer the jimhillr.com registration to it from AWS (Route 53 Domains), keep its nameservers as they are (Cloudflare's since 2026-12-09), turn on auto-renew, and make a Porkbun API key for the infra-credentials environment. Do it only after Jim accepts infra decision 0001 (infra/docs/decisions/0001-domain-registrar.md), and preferably once the DNS move (done 2026-12-09) has settled for a few days. Takes AWS out of the project and unblocks the porkbun stack in infra.

## Why it can't be automated

Opening an account, paying for a transfer, the auth code from Jim's AWS account and the first API key are all steps in Jim's own accounts; agents never hold a credential that can move or pay for a domain.

## Runbook

[Transfer jimhillr.com from AWS to Porkbun](../../standards/docs/runbooks/transfer-jimhillr-com-to-porkbun.md)
