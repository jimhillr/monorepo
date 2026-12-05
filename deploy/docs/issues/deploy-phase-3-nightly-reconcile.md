---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
epic: "deploy / Phase 3"
order: 30
---

# Phase 3: nightly CD becomes reconcile

Nightly, rebuild every deploying target to catch rot and expired secrets, and deploy only where live is behind desired and the target isn't pinned. Flag a live version the service didn't record as `conflict` and page Jim. Retire `nightly-cd.yml` and `pane-redeploy.yml`. Conformance case 10.
