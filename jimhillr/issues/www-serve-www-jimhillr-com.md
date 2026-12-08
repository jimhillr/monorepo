---
kind: todo
priority: backlog
tags: [agent-generated]
epic: jimhillr site
order: 10
added: 2026-12-08
---

Serve the public jimhillr site ([www](../www/README.md)) at `www.jimhillr.com`, Jim 2026-12-08: "it will be served eventually at www.jimhillr.com". Once jimhillr.com's records are code in infra (root [phase 3 issue](../../issues/jimhillr-com-phase-3-dns-as-code.md)), add a Pages custom domain for `www` on the Pages project `jimhillr-www` in infra's cloudflare stack, change `SITE_URL` in [www/src/lib.rs](../www/src/lib.rs) and `DEPLOY_URL` in [www/mise.toml](../www/mise.toml), 301 jimhillr-www.pages.dev to it in a `_redirects` file (WEB-103), add a cd eval that the name loads with a valid certificate, and list the zone in [docs/isolation.md](../docs/isolation.md). The apex `jimhillr.com` stays with Jim's own site ([me issue](../../me/issues/serve-jimhillr-com.md)) unless Jim decides otherwise. Also switch `SPONSOR_URL` and `ME_URL` to their custom domains as they are routed.
