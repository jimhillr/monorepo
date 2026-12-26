---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
replaced_by: [deploy/docs/issues/deploy-phase-3-tofu-dispatch.md]
---

An Infra Apply run that waits for Jim's approval in `infra-credentials` holds the `infra` concurrency group (`cancel-in-progress: false` in `.github/workflows/infra-apply.yml`), so every later push to `main` queues behind it, however old it is. On 2026-12-12 a Dec 9 run (48235768714) blocked the Blue Eel management apply (48940037643) until it was cancelled by hand. Each run applies exactly the plan it saved from its own commit, which is right for decision 0010 (Jim approves exactly what is applied), but OpenTofu converges to the desired state on main, so a newer run always supersedes an older one: the older plan is either stale (tofu refuses it once state changed) or a subset of the newer one. Fix: when Infra Apply starts on a newer `main` commit, cancel any older Infra Apply run still waiting on an environment approval (a first job that lists the workflow's `waiting` runs and cancels those with an older `head_sha`), so Jim only ever sees the latest plan; or split plan and apply into separate concurrency groups so only apply jobs serialize. Keep: one apply at a time on state, and the saved-plan apply with its SHA-256 check. Add a test for the cancel step and update the workflow's header comment. Jim, 2026-12-12: "Infra applies should be idempotent right, so any apply will update to latest desires state."

Replaced by [moving plan and apply off GitHub](../../deploy/docs/issues/deploy-phase-3-tofu-dispatch.md), which now carries the rule that the newest plan replaces older ones.
