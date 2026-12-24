---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 10
added: 2026-12-24
---

Phase 1 of [deploy decision 0004](../docs/decisions/0004-deploy-deliver-distribute.md), and it starts only once Jim has accepted that decision. Prove each Cloudflare claim in its Context on one throwaway Worker with a D1 database and static assets (an `s1` resource, removed after): `wrangler versions upload` serves nothing; the Version URL and the `Cloudflare-Workers-Version-Overrides` header both reach a version at 0% on the real host; a 10/90 split and a shift back each take seconds; the last 100 versions can be used. Answer the open questions and write them into the decision: what cron triggers, queue consumers and static assets do during a split; whether `d1 migrations apply` can run before the upload; whether Version URLs can be turned off per Worker; and, with the risk reviewer, whether apps need a `Cloudflare-Workers-Version-Key` and what key adds no tracking (item 11). Done when a research note in `deploy/docs/research/` records each answer with the commands run, and any claim that proved wrong is fixed in the decision.
