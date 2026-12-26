---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-26
---

Give to-dos a third priority level, `polish`, picked after every `backlog` one (Jim, 2026-12-26: "do most valuable work first without churning on polish"). `priority` and `backlog` can't say it today, so a wording tweak and a missing feature sit side by side in `backlog`.

1. Add `polish` to the `priority` field in [issue-management.md](../../standards/docs/issue-management.md), `standards/scripts/issues.sh`, `chores/src/issues.rs`, `chores new-issue` and pane's snapshot. Touching `issues.sh` makes many projects "affected", so land it on a quiet day.
2. In `chores next-task`, take `polish` only when no other to-do in the same half qualifies.
3. Sort the open backlog, project by project: polish is work nobody would miss for a month (spacing, wording, refactors with no bug behind them). Never call accessibility, privacy, safety or security work polish.

Done when `next-task` never offers polish while a more valuable to-do is open.
