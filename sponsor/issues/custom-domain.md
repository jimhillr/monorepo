---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 40
added: 2026-12-07
---

Route `sponsor.jimhillr.com` to the `jimhillr-sponsor` Worker through infra (a Workers custom domain or route on the jimhillr.com zone, decision 0007; no dashboard clicks, risk decision 0003), then set `PORTAL_ORIGIN` in [wrangler.toml](../wrangler.toml) and `DEPLOY_URL` in [mise.toml](../mise.toml) to it. Until then the portal lives at its workers.dev address. Check first that the jimhillr.com zone is on Cloudflare ([infra decision 0001](../../infra/docs/decisions/0001-domain-registrar.md)). $0.
