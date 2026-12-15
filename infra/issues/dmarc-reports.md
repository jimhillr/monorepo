---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-15
---

Turn on DMARC aggregate reports for jimhillr.com (EML-104 in standards/docs/email.md). Our DMARC record is `v=DMARC1; p=reject;` with no `rua`, so nobody hears when someone spoofs jimhillr.com or our own mail starts failing SPF or DKIM. Cloudflare's DMARC Management is free and adds a Cloudflare-hosted `rua` address to the record (`PATCH /zones/{zone_id}/email/auth/dmarc-reports` with `enabled: true`), but the Cloudflare OpenTofu provider 5.30.0 has no resource for it (checked 2026-12-15: only `email_routing_*`, `email_security_*` and `email_sending_subdomain`). Do it in IaC, never by hand: either a provider bump that adds the resource, or an idempotent Infra Apply step for that one endpoint, the way Infra Mint keeps Auth0's email provider. Then have pane read the report summary (`GET` on the same path) and show failures. Done when the live `_dmarc.jimhillr.com` record carries the `rua` address and the setting is in the repo.
