---
kind: fix
priority: priority
tags: [agent-generated]
epic: deploy / Phase 1
order: 10
added: 2026-11-29
---

The phase 1 stopgap (`docs/issues/deploy-phase-1-push-main-stopgap.md`, plan section 9) puts a per-project `concurrency` group on the deploy job in `mise-projects.yml`. That job also runs `mise run ci` and the evals, and GitHub cancels a pending run in a group when a newer one queues, so quick back-to-back merges would skip CI and evals for the middle commit: the exact bug `push-main.yml` removed its concurrency group to fix. Before working the stopgap, amend it: split deploy into its own job after ci (with the group only there), so a cancelled pending deploy is a harmless coalesce while CI still runs for every commit, and keep `deploy-check.sh` right before the upload. Update the stopgap issue and plan section 9 together. Found by the [operate audit](../docs/audits/2026-11-29-operate-decision-drift.md), finding 3.
