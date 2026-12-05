---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Dev-plane data model / Phase 2: chores"
order: 20
added: 2026-11-29
---

Make `chores` use `jimhillr_model` instead of matching strings: `gate` reads review domains and planes as `ReviewDomain` and `Plane`, `badges` maps its tags to `ReviewDomain`, and `next-task` reads projects as `Project`. Add the crate as a path dependency; delete the string constants it replaces. Why: [decision 0001](../docs/decisions/0001-dev-plane-data-model.md) point 7.
