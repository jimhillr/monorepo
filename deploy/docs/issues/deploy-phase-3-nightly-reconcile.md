# Phase 3: nightly CD becomes reconcile

- Epic: deploy
- Phase: 3
- Priority: medium

Nightly, rebuild every deploying target to catch rot and expired secrets, and deploy only where live is behind desired and the target isn't pinned. Flag a live version the service didn't record as `conflict` and page Jim. Retire `nightly-cd.yml` and `pane-redeploy.yml`. Conformance case 10.
