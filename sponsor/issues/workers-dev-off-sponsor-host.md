---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 3: move holders to the new hosts"
order: 40
added: 2026-12-12
---

Serve the sponsor portal at `https://sponsor.jimhillr.com` once infra phase 2 lands: `PORTAL_ORIGIN` in [wrangler.toml](../wrangler.toml) (Stripe's return URLs), `DEPLOY_URL`, the threat model, README and user guide here, and `SPONSOR_URL` in `me/src/lib.rs` (the jimhillr site already links the new host). Check a test checkout returns to the new host. [Plan](../../infra/docs/plans/2026-12-workers-dev-off.md).

Until then search engines are told the wrong address: on 2026-12-24 every page on `sponsor.jimhillr.com` still names `https://jimhillr-sponsor.jim-hill-r.workers.dev` in its canonical link, and so does `llms.txt`, because both are built from `PORTAL_ORIGIN` (WEB-103 in [web.md](../../standards/docs/web.md)). It is the likely page behind "Duplicate, Google chose different canonical than user" (1 page) in Search Console's `jimhillr.com` report of 2026-12-20, which names no addresses. Done when the canonical links and `llms.txt` name `sponsor.jimhillr.com`, with a cd eval that reads them on the live site.
