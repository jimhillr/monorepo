---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "deploy / Phase 0"
order: 0
---

# Phase 0: lease Durable Object and deploy Workflow, local

Build `jimhillr-deploy` under `wrangler dev`: one SQLite Durable Object per target with `acquire`, `renew`, `check` and `complete`, fencing tokens, 15-minute leases with alarm expiry, `superseded`, `wait` (depends_on), `pinned` and `held` answers, and a Workflow that runs upload, check, switch, smoke and complete or roll back. Conformance cases 1 to 7 from the plan (section 8) pass locally. Nothing deploys to the Cloudflare account. Save as patches in project files until a forge accepts merges.
