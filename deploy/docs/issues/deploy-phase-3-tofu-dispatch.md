---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
epic: "deploy / Phase 3"
order: 30
---

# Phase 3: CD dispatches OpenTofu jobs to the primary forge

When an open change that touches `infra/**` gets a new commit, CD dispatches a plan job to that forge's runner, in a protected job that doesn't run the MR's CI config, and posts `jimhillr/infra-plan` through the gate. On `forge.change.landed`, CD takes the `infra` lease and dispatches plan-then-apply on the primary forge (`workflow_dispatch` on GitHub, the pipeline trigger API on GitLab). The job checks its fencing token before apply and reports back. Infra tokens stay in the forge's protected `infra` environment. Retire the push-triggered `infra-apply.yml` and `tofu-state-deploy.yml` triggers. Jim chose (2026-12-20) to run jobs that need an OS as Cloudflare Container steps from the job engine, so dispatch plans and applies there instead of to a forge runner; drift moved to [jobs-infra-drift](../../../operate/issues/jobs-infra-drift.md), and its OpenTofu step is there to build on: `operate/job_runner/src/tofu.rs` (each stack's state, credentials and exact variables) and `operate/job_runner/container/src/infra_drift.rs` (runs OpenTofu) ([plan](../../../operate/docs/plans/2026-12-off-github-actions.md)).

The newest plan replaces an older one still waiting for approval, so Jim only ever sees the latest ([why](../../../infra/issues/infra-apply-supersede-stale-runs.md)).

The event hub has no event for a new commit on an open change yet. Add one beside `forge.change.landed`, sent by the gate, with the head commit and the changed paths, and send the plan's status back through the gate. The target map's `after` already makes a target wait for `infra` when one landing changes both.
