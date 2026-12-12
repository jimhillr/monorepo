---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Edge flags / Phase 1: shared crate and the jimhillr site"
order: 15
added: 2026-12-12
---

First, once infra's route has applied, set `DEPLOY_URL` in [www_worker/mise.toml](../www_worker/mise.toml) to https://www.jimhillr.com and `workers_dev = false` in its wrangler.toml. Then retire the jimhillr site's old Pages project `jimhillr-www` now that the Worker `jimhillr-www` ([www_worker](../www_worker/README.md)) serves www.jimhillr.com through a Workers route (`Target::Routed` in [zones.rs](../../infra/src/stacks/zones.rs), Jim 2026-12-12: "I don't want to over engineer this to prevent some downtime"). Point the Auth0 branding and sign-in page links (`WWW_URL` in [auth0_branding.rs](../../infra/src/stacks/auth0_branding.rs), [login_page.html](../../infra/src/stacks/login_page.html)) and the user guide at https://www.jimhillr.com; have infra forget www's `CNAME` and Pages custom domain with `removed` blocks (IaC never deletes, IAC-001); then turn its `[[keep]]` in [standards/resources.toml](../../standards/resources.toml) into a `[[retired]]` entry so the cleanup workflow deletes the Pages project and the record. Once the record is gone, www can become a Workers custom domain (`Target::Worker`) like every other Worker host, if that is still wanted.
