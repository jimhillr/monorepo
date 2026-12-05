---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Deploy decision 0001 changes two points of standards decision 0001 (deploy feedback loop) without either saying so: point 1's "production deploys ... recorded as a GitHub deployment in a `production` environment" (deploy plan section 7 moves records to `jimhillr-deploy`, because GitLab Free has no protected environments) and point 8's blind nightly redeploy (plan 5.9 makes it a reconcile). The 2026-11-26 row in `standards/docs/mise.md` repeats them. Add "Amended by deploy decision 0001 (points 1 and 8)" to standards 0001's status and a "Supersedes" line to deploy 0001, per `standards/docs/decisions/README.md`. Found by the [operate audit](../docs/audits/2026-11-29-operate-decision-drift.md), finding 7.
