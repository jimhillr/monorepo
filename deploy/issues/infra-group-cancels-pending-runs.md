---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
replaced_by: [operate/issues/jobs-infra-drift.md, deploy/docs/issues/deploy-phase-3-tofu-dispatch.md]
---

`infra-apply.yml`, `infra-drift.yml`, `infra-mint.yml` and `tofu-state-deploy.yml` share one workflow-level `concurrency: infra` group. GitHub keeps one running and one pending run per group and cancels the older pending one when a third arrives, whatever `cancel-in-progress` says (the same behavior `push-main.yml`'s comment records). So a pending infra apply can be cancelled by a scheduled drift check (Mondays 15:30 UTC), a quarterly mint or a `tofu_state` deploy, and that change never applies until the next `infra/**` push. It is likeliest while `apply-credentials` waits for Jim's `infra-credentials` approval, because the run holds the group the whole time. Drift plans with `-lock=false` and decision 0001's plan (section 5.7 point 4) says drift needs no lease, so: give `infra-drift.yml` its own group; make a cancelled infra-apply visible (a follow-up run, or fail the next run when the last `infra/**` commit has no successful apply); and correct the plan's section 1 table, which says the group serializes these runs. Found by the [operate audit](../docs/audits/2026-11-29-operate-decision-drift.md), finding 2.

Replaced by moving drift, then plan and apply, off GitHub: the [`infra` lease](../docs/issues/deploy-phase-3-tofu-dispatch.md) queues runs instead of cancelling them.
