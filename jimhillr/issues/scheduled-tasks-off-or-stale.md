---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-05
---

The scheduled process inventory (`chores schedules --live`, 2026-12-05) found the agent scheduled tasks out of step with the rules. Each step changes a live scheduled task, so do it from a thread and update the doc in `standards/docs/scheduled-tasks/` in the same PR:

- **Memory harvest** ([doc](../../standards/docs/scheduled-tasks/memory-harvest.md)) has no task at all, though `AGENTS.md` says it runs daily. Create it from the doc, or change `AGENTS.md`.
- **PR triage** ([doc](../../standards/docs/scheduled-tasks/pr-triage.md)) is off; its prompt turns on GitHub auto-merge, which the gate now forbids. Rewrite the prompt for the gate before re-enabling.
- **Weekly human issues digest** was retired 2026-12-15 (Jim: "That seems unnecessary right, since we have pane doing that now?"): the task is gone, its doc deleted, and pane shows human tasks. **Weekly deep project review** is off for [standards decision 0045](../../standards/docs/decisions/0045-deterministic-project-reviews.md).
- The table in [agent-operations.md](../docs/agent-operations.md#scheduled-tasks) is a hand-kept list the inventory replaces; delete it once PR #1139 (which edits it) lands.

Done when `chores schedules --live` on a fresh `list_triggers` export reports nothing and every doc says why it is live or off.
