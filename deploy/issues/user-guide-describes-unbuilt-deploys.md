---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

The deploy user guide and the break-glass runbook tell Jim to use things that don't exist yet: `chores deploy freeze`, `unfreeze`, `unpin`, `rollback` and `record-break-glass`, `DEPLOY_BREAK_GLASS=1`, pane's pin view and automatic rollback on failed smoke tests. None of them is in `chores/src/`, the workflows or pane; they arrive in phases 2 and 3 of decision 0001. During an incident Jim would run a command that fails. Rewrite `docs/user/README.md` and `docs/runbooks/break-glass-deploy.md` with a "Today" section first: a failed cd eval only turns Push Main CI/CD red (no rollback, no pin, no page); roll back by running Push Main CI/CD by hand with `project` and `ref` (standards/docs/mise.md); that rollback lasts only until the next push or Weekly CD at 10:30 UTC Sunday; and the Cloudflare dashboard rollback. Keep the phase 2 behavior in a "After phase 2" section. Found by the [operate audit](../docs/audits/2026-11-29-operate-decision-drift.md), finding 1.
