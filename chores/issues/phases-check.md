---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "SDLC phases / Phase 3: a phases check"
order: 30
added: 2026-12-08
---

Add a `chores phases` check to the audit: every docs/project.toml has a valid `phase`, `status` is only active or on-hold, only plane = product is `promoted`, and a PR that changes `phase` names each gate ID of the new phase (PH-1xx to PH-4xx) in its body, with `needs-human` for preview, live, promoted and retired ([product-lifecycle.md](../../standards/docs/product-lifecycle.md#phase-gates), [decision 0039](../../standards/docs/decisions/0039-sdlc-phases.md)). Later, a `--evidence <project>` mode gathers the agent-checkable gates (CI, user docs, cost, threat, evals) so a phase change PR takes minutes. One module, registered on its own (small files rule).
