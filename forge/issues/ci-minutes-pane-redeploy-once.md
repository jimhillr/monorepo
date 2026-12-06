---
kind: todo
priority: backlog
tags: [agent-generated]
epic: CI minutes
order: 60
added: 2026-12-06
---

Pane redeploy (.github/workflows/pane-redeploy.yml) rebuilds and redeploys pane/cloudflare after every Push Main CI/CD run, which already deployed pane (`deploy-on-every-push`), so pane is built twice per landing: 345 pane/cloudflare jobs and about 1,370 billed minutes a week. Deploy it once, after the evals are stored, or have pane read the evals-results branch at request time instead of build time. Phase 5 deletes the workflow later ([phase 5](private-github-phase-5-deploys-off-runners.md), [CI minutes](../docs/research/2026-12-ci-minutes.md)).
