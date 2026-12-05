---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
epic: "deploy / Phase 3"
order: 30
---

# Phase 3: CD dispatches OpenTofu jobs to the primary forge

On `mr-updated` for `infra/**`, CD dispatches a plan job to that forge's runner, in a protected job that doesn't run the MR's CI config, and posts `jimhillr/infra-plan` through the gate. On `merged`, CD takes the `infra` lease and dispatches plan-then-apply on the primary forge (`workflow_dispatch` on GitHub, the pipeline trigger API on GitLab). The job checks its fencing token before apply and reports back. Infra tokens stay in the forge's protected `infra` environment. Retire the push-triggered `infra-apply.yml`, `infra-drift.yml` and `tofu-state-deploy.yml` triggers.
