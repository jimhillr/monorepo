---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "SDLC phases / Phase 2: every project has a phase"
order: 20
added: 2026-12-08
---

Add `phase` to the docs/project.toml of every project that lacks one (26 of 37 on 2026-12-08), choosing the phase whose gates it meets ([product-lifecycle.md](../standards/docs/product-lifecycle.md#phases)). Then remove `status` from every docs/project.toml: the `on-hold` phase replaces decision 0022's `status = "on-hold"`, and forge, performance, me, pay, deploy, genai, operate, sponsor and reliability misuse it for a plan phase (`phase-0` and so on), which belongs in their plan. Update the readers of `status` (chores/src/planes.rs, pane/snapshot) to read `phase`, and make `chores next-task` treat `phase = "on-hold"` like `hold` in genai/priorities.toml so the two can't disagree.
