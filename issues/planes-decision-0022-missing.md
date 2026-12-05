---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Decision 0022 (`docs/project.toml`) is cited by `chores/src/tiers.rs`, `standards/docs/planes.md` and the project.toml files of deploy, forge and secrets, but no 0022 record exists in `standards/docs/decisions/` or its README. Find where it was proposed (`chores/src/tiers.rs` says product strategy phase 1) and add it, or point the citations at planes.md; then give every top-level project a `docs/project.toml` with `plane` and `kind` (only 3 of 31 have the file, 1 has both), coordinating with [planes-rename](planes-rename.md). Found by the [planes actor](../standards/docs/audits/2026-11-29-planes-decision-drift.md#6-decision-0022-is-cited-everywhere-and-doesnt-exist).
