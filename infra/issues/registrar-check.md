---
kind: todo
priority: backlog
tags: [agent-generated, agent-ignore]
added: 2026-12-07
---

Once jimhillr.com is registered at Cloudflare Registrar ([infra 0001](../docs/decisions/0001-domain-registrar.md), human task [transfer-jimhillr-com-to-cloudflare-registrar](../../issues/human/transfer-jimhillr-com-to-cloudflare-registrar.md)), add a read-only check of the Registrar API (GET /accounts/{account_id}/registrar/registrations/jimhillr.com) to the weekly domain check ([phase 1](../../issues/jimhillr-com-phase-1-domain-lookup.md)) that fails when auto_renew is off or the name expires within 60 days, with a read-only token scope. The OpenTofu provider has no registrar resource since 5.28, so this check replaces IaC for the registrar. In the same PR, record the domain as a yearly cost ($11.17, vendor Cloudflare) in [cost.toml](../docs/cost.toml). Remove agent-ignore when Jim says the transfer is done.
