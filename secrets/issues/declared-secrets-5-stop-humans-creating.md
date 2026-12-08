---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Declared secrets / Phase 5: stop humans creating names"
order: 50
added: 2026-12-08
---

Phase 5 of [secrets decision 0003](../docs/decisions/0003-declared-secrets-named-by-kind.md). Check on each vendor's current docs and pricing (Cloudflare, GitHub, GitLab) whether a role can edit a secret's value but not create a name, and whether any vendor can refuse a secret name outside the reserved set (for example a GitHub ruleset or a GitLab variable name policy), and whether Secrets Store per-secret permissions allow it on the free plans. Record the answer in the decision. If one can, put the role in `infra` and add a human task with its runbook for Jim to use it; if none can, keep the daily drift report as the control and say so in the [stance](../docs/stance.md).
