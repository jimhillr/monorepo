---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 3: move holders to the new hosts"
order: 40
added: 2026-12-12
---

Serve the sponsor portal at `https://sponsor.jimhillr.com` once infra phase 2 lands: `PORTAL_ORIGIN` in [wrangler.toml](../wrangler.toml) (Stripe's return URLs), `DEPLOY_URL`, the threat model, README and user guide here, and `SPONSOR_URL` in `me/src/lib.rs` (the jimhillr site already links the new host). Check a test checkout returns to the new host. [Plan](../../infra/docs/plans/2026-12-workers-dev-off.md).
