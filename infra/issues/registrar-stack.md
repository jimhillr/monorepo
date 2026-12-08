---
kind: todo
priority: backlog
tags: [agent-generated, agent-ignore]
added: 2026-12-07
---

Once jimhillr.com and eel.education are at Porkbun ([plan](../docs/plans/2026-12-move-domains-off-aws.md), [infra 0001](../docs/decisions/0001-domain-registrar.md), human task [transfer-jimhillr-com-to-porkbun](../../issues/human/transfer-jimhillr-com-to-porkbun.md)): generate terrars bindings for the `jianyuan/porkbun` provider (same terrars version as the pin, see infra/README.md) and add a `porkbun` stack that owns jimhillr.com's and eel.education's nameservers (Cloudflare's), auto-renew and DNSSEC DS record, with no change on first apply, applied only through the `infra-credentials` environment because its key can register domains; add a plan guard that refuses any new domain registration without Jim's approval. Add the registrar's expiry and auto-renew to the weekly domain check ([phase 1](../../issues/jimhillr-com-phase-1-domain-lookup.md)), and record each domain as a yearly cost ($11.81 and about $28.32, vendor Porkbun) in [cost.toml](../docs/cost.toml). Remove agent-ignore when Jim says the jimhillr.com transfer is done (eel.education can join when its transfer is).
