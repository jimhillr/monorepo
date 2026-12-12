---
kind: todo
priority: backlog
tags: [agent-generated]
epic: jimhillr site
order: 10
added: 2026-12-08
---

Serve the public jimhillr site ([www](../www/README.md)) at `www.jimhillr.com`, Jim 2026-12-08: "it will be served eventually at www.jimhillr.com". Infra's cloudflare stack makes `www` a custom domain of the Pages project `jimhillr-www` and 301s the apex `jimhillr.com` to it (Jim, 2026-12-09; [zones.rs](../../infra/src/stacks/zones.rs)). Once that has applied, change `SITE_URL` in [www/src/lib.rs](../www/src/lib.rs) and `DEPLOY_URL` in [www/mise.toml](../www/mise.toml), 301 jimhillr-www.pages.dev to it in a `_redirects` file (WEB-103), add cd evals that www loads with a valid certificate and the apex answers 301 to it, claim both hosts in the threat model, and list the zone in [docs/isolation.md](../docs/isolation.md) (the first of www and me to do so adds the `jimhillr-com-zone` shared resource, owner infra, to `SHARED` in chores/src/isolation.rs and the table in standards/docs/project-isolation.md). Also switch `SPONSOR_URL` and `ME_URL` to their custom domains as they are routed (`ME_URL`: https://me.jimhillr.com).
