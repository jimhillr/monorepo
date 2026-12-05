---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-01
---

Split `standards/settings.toml` (388 lines, one hand-made setting per entry) into one file per setting under `standards/settings/`, and have the readers (the weekly digest's settings checks, the audit) read the folder. Every PR that adds a setting appends to the same file, so parallel PRs collide there: the gate refused a landing on 2026-12-01 because a branch and main both changed it. Update the AGENTS.md and docs references to the new folder. Follows the small-files rule in AGENTS.md (Jim, 2026-12-01).
