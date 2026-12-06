---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-05
---

The scheduled process inventory (`chores schedules --live`, 2026-12-05) found the agent scheduled tasks out of step with the rules. Each step changes a live scheduled task, so do it from a thread and update the doc in `standards/docs/scheduled-tasks/` in the same PR:

- **Weekly git host conformance** ([doc](../../standards/docs/scheduled-tasks/git-host-conformance.md)) is live with a stale prompt: scratch-clone patches from 2026-11, "jimhillr-agt is suspended", GitLab MR !30. Refresh it to run the conformance suite from `main` against both forges, or retire it if the gate replaced it; ask Jim which.
- **Memory harvest** ([doc](../../standards/docs/scheduled-tasks/memory-harvest.md)) has no task at all, though `AGENTS.md` says it runs daily. Create it from the doc, or change `AGENTS.md`.
- **PR triage** ([doc](../../standards/docs/scheduled-tasks/pr-triage.md)) is off; its prompt turns on GitHub auto-merge, which the gate now forbids. Rewrite the prompt for the gate before re-enabling.
- **Weekly human issues digest** and **Weekly deep project review** are off with prompts that name retired `HUMAN_ISSUES.md` and `ISSUES.md` files. Refresh and re-enable them, or record why they stay off.
- The table in [agent-operations.md](../docs/agent-operations.md#scheduled-tasks) is a hand-kept list the inventory replaces; delete it once PR #1139 (which edits it) lands.

Done when `chores schedules --live` on a fresh `list_triggers` export reports nothing and every doc says why it is live or off.
