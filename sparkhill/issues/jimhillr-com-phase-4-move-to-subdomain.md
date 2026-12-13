---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "jimhillr.com / Phase 4: move each site"
order: 60
added: 2026-11-28
---

Move sparkhill (two Pages sites (website and blue_eel); blue.eel.education is out of scope) to sparkhill.jimhillr.com and blue-eel.jimhillr.com (SUB-002; the management app is manage.blue-eel.jimhillr.com, sparkhill decision 0003) after phase 3: add the custom domain and CNAME in infra, change DEPLOY_URL, the threat model's surface url, the user guide, README and evals to the new address (and the `url` in the project's `docs/public.toml`, the jimhillr site's card) (keep an eval that the old address still answers), change the canonical origin (`blue_eel_cloudflare/src/site.rs`, `ORIGIN`, and the links in `blue_eel/index.html`), and list the jimhillr.com zone under Shared resources in docs/isolation.md with a migration guide. Plan: [2026-11-jimhillr-com.md](../../standards/docs/plans/2026-11-jimhillr-com.md), decision [0031](../../standards/docs/decisions/0031-jimhillr-com.md).
