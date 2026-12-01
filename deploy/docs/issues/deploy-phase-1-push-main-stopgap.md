---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "deploy / Phase 1"
order: 10
---

# Phase 1: stop out-of-order deploys on the current primary

`standards/scripts/deploy-check.sh` checks and then deploys, so an older merge can finish last and stay live, and nightly CD can race a push. Until the deploy service is live, give each project's deploy job in `mise-projects.yml` a `concurrency` group named after the project, with `cancel-in-progress: false`, and run `deploy-check.sh` again right before `wrangler`. This only works on one host, which is the interim rule.
