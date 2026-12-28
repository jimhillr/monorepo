---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
replaced_by: [deploy/docs/issues/deploy-phase-3-tofu-dispatch.md]
---

`infra-apply.yml`, `infra-mint.yml` and `tofu-state-deploy.yml` share one workflow-level `concurrency: infra` group. GitHub keeps one running and one pending run per group and cancels the older pending one when a third arrives, whatever `cancel-in-progress` says (the same behavior `push-main.yml`'s comment records). So a pending infra apply can be cancelled by a quarterly mint or a `tofu_state` deploy, and that change never applies until the next `infra/**` push. It is likeliest while `apply-credentials` waits for Jim's `infra-credentials` approval, because the run holds the group the whole time. So: make a cancelled infra-apply visible (a follow-up run, or fail the next run when the last `infra/**` commit has no successful apply); and correct the plan's section 1 table, which says the group serializes these runs. Found by the [operate audit](../docs/audits/2026-11-29-operate-decision-drift.md), finding 2.

Drift has left GitHub. Replaced by moving plan and apply off it too: the [`infra` lease](../docs/issues/deploy-phase-3-tofu-dispatch.md) queues runs instead of cancelling them.
