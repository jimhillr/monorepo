---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "jimhillr.com / Phase 4: move each site"
order: 80
added: 2026-11-28
---

Move cookbook (Pages site with sign-in; add the new origin to its Auth0 callback, logout and web origin URLs and to PostHog's allowed hosts (credential changes, Jim approves)) to cookbook.jimhillr.com after phase 3: add the custom domain and CNAME in infra, change DEPLOY_URL, the threat model's surface url, the user guide, README and evals to the new address (and the `url` in the project's `docs/public.toml`, the jimhillr site's card) (keep an eval that the old address still answers), add a canonical link, and list the jimhillr.com zone under Shared resources in docs/isolation.md with a migration guide. Plan: [2026-11-jimhillr-com.md](../../standards/docs/plans/2026-11-jimhillr-com.md), decision [0031](../../standards/docs/decisions/0031-jimhillr-com.md).
