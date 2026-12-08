---
kind: todo
priority: priority
tags: [agent-generated]
epic: "jimhillr.com site / Phase 2: serve it from Cloudflare"
order: 20
added: 2026-12-07
---

Once jimhillr.com's records are code in infra (root [phase 3 issue](../../issues/jimhillr-com-phase-3-dns-as-code.md)), point jimhillr.com, me and app at the Pages project jimhillr-me in infra's cloudflare stack instead of jimhillr.netlify.app, with Pages custom domains. `www` goes to the public jimhillr site instead ([issue](../../jimhillr/issues/www-serve-www-jimhillr-com.md), Jim 2026-12-08: "it will be served eventually at www.jimhillr.com"). Change `SITE_URL` in [src/lib.rs](../src/lib.rs) and `DEPLOY_URL` in [mise.toml](../mise.toml) to https://jimhillr.com, 301 the other two names and jimhillr-me.pages.dev to it in a `_redirects` file (WEB-103), add cd evals that each name loads the site with a valid certificate, and add docs/isolation.md listing the zone under Shared resources. Then ask Jim to retire Netlify ([human task](../../issues/human/retire-netlify.md)). Plan: [infra decision 0001](../../infra/docs/decisions/0001-domain-registrar.md).
