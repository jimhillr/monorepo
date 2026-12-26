---
id: HUM-FCXW
project: infra
added: 2026-12-08
unblocks: issues/human/transfer-eel-education-to-porkbun.md
runbook: standards/docs/runbooks/move-eel-education-dns-to-cloudflare.md
---

## Requirement

List every record in the `eel.education` Route 53 hosted zone, turn DNSSEC off if it is on, add `eel.education` to the Cloudflare account on the Free plan with the same records (`blue.eel.education` as a DNS-only `CNAME` to its CloudFront distribution, and the ACM validation `CNAME`), switch the nameservers at AWS to Cloudflare's, and delete the hosted zone a week later. First step of moving the name off AWS (plan infra/docs/plans/2026-12-move-domains-off-aws.md); unblocks the `eel.education` transfer to Porkbun.

## Why it can't be automated

Adding a zone and changing a domain's nameservers are account-level actions on a domain Jim pays for, in his AWS and Cloudflare accounts; agents never hold an AWS credential or one that can move a domain.

## Runbook

[Move eel.education's DNS from Route 53 to a free Cloudflare zone](../../standards/docs/runbooks/move-eel-education-dns-to-cloudflare.md)
