---
kind: todo
priority: priority
tags: [agent-generated]
epic: "jimhillr.com / Phase 4: move each site"
order: 60
added: 2026-11-28
---

Move sparkhill's two Pages sites to `sparkhill.jimhillr.com` and `blue-eel.jimhillr.com` (SUB-002; blue.eel.education is out of scope). The CNAMEs, Pages custom domains and threat model surfaces landed on 2026-12-13; once the infra apply runs and both hosts serve `/version.json` with the deployed commit, change `DEPLOY_URL` (`cloudflare/mise.toml`, `blue_eel_cloudflare/mise.toml`), the existing surfaces' url, the user guide, README and evals to the new address (and the `url` in the project's `docs/public.toml`, the jimhillr site's card) (keep an eval that the old address still answers), and change the canonical origin (`blue_eel_cloudflare/src/site.rs`, `ORIGIN`, and the links in `blue_eel/index.html`). `WebApp::at_host` in infra (PR [#1506](https://github.com/jimhillr/monorepo/pull/1506)) points the infra web app at the new host. Plan: [2026-11-jimhillr-com.md](../../standards/docs/plans/2026-11-jimhillr-com.md), decision [0031](../../standards/docs/decisions/0031-jimhillr-com.md).
