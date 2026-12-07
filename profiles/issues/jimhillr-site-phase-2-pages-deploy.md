---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "jimhillr.com site / Phase 2: serve it from Cloudflare"
order: 20
added: 2026-12-07
---

After phase 1: deploy the rebuilt site to the Cloudflare Pages project jimhillr-profiles (naming FT-006) through the shared deploy tasks, then, once jimhillr.com's records are code in infra (root [phase 3 issue](../../issues/jimhillr-com-phase-3-dns-as-code.md)), point jimhillr.com, www, me and app at it in infra's cloudflare stack instead of jimhillr.netlify.app, with Pages custom domains. Add evals that each name loads the new site with a valid certificate, list the zone under Shared resources in profiles' docs/isolation.md, then ask Jim to retire Netlify ([human task](../../issues/human/retire-netlify.md)).
