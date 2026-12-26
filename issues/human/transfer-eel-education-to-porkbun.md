---
id: HUM-G21A
project: infra
added: 2026-12-08
unblocks: infra/issues/registrar-stack.md
runbook: standards/docs/runbooks/transfer-jimhillr-com-to-porkbun.md
hold: "Jim isn't paying for the transfer yet (2026-12-19); keep the task listed"
---

## Requirement

Once `eel.education`'s DNS is on Cloudflare and has loaded fine for a few days (issues/human/move-eel-education-dns-to-cloudflare.md), unlock the name at AWS (Route 53 Domains), get its auth code, transfer it to the Porkbun account (about $27.32, which adds a year), keep Cloudflare's nameservers, and turn on auto-renew, the transfer lock and API access. Do it only after Jim accepts infra decision 0001 (infra/docs/decisions/0001-domain-registrar.md). With the `jimhillr.com` transfer, this takes the last name off AWS (plan infra/docs/plans/2026-12-move-domains-off-aws.md).

## Why it can't be automated

Paying for a transfer and the auth code from Jim's AWS account are steps in Jim's own accounts; agents never hold a credential that can move or pay for a domain.

## Runbook

[Transfer jimhillr.com from AWS to Porkbun](../../standards/docs/runbooks/transfer-jimhillr-com-to-porkbun.md) (its "Other names" section covers `eel.education`)
