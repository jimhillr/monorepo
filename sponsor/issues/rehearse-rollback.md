---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 52
added: 2026-12-12
---

Rehearse a rollback of the jimhillr-sponsor Worker (PH-406, G13) by the deploy project's procedure ([deploy/AGENTS.md](../../deploy/AGENTS.md)): roll back to the previous version through Push Main CI/CD, confirm `/version.json` names it, then roll forward, and record the date and run links in [live-readiness.md](../docs/live-readiness.md). Never by hand with wrangler (security rule 8). Also check what a rollback does to `STRIPE_PORTAL_KEY`: a Worker version holds the secret value it had, so rolling back past a key roll brings back the dead key and every checkout fails with 502 until the secret is edited again; write the step into the procedure ([secrets-audit.md](../docs/secrets-audit.md)). $0.
