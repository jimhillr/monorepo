---
kind: todo
priority: priority
tags: [agent-generated]
epic: "jimhillr.com site / Phase 2: serve it from Cloudflare"
order: 20
added: 2026-12-07
---

Serve Jim's site at `https://me.jimhillr.com` once infra's cloudflare stack has applied the jimhillr.com zone ([zones.rs](../../infra/src/stacks/zones.rs)): it makes `me.jimhillr.com` a custom domain of the Pages project jimhillr-me and 301s `app.jimhillr.com` to it, while the apex 301s to `www` (Jim, 2026-12-09 and 2026-12-12: me and app "can point to our new 'me' project"). Here: change `SITE_URL` in [src/lib.rs](../src/lib.rs) and `DEPLOY_URL` in [mise.toml](../mise.toml) to https://me.jimhillr.com, 301 jimhillr-me.pages.dev to it in a `_redirects` file (WEB-103), add cd evals that me loads with a valid certificate and app answers 301 to it, claim both hosts in [docs/threat.toml](../docs/threat.toml), and list the zone under Shared resources in docs/isolation.md (the first of www and me to do so adds the `jimhillr-com-zone` shared resource, owner infra, to `SHARED` in chores/src/isolation.rs and the table in standards/docs/project-isolation.md). Then ask Jim to retire Netlify ([human task](../../issues/human/retire-netlify.md)). Plan: [infra decision 0001](../../infra/docs/decisions/0001-domain-registrar.md).
