---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Add a `chores next-actor --count n --working <projects>` command that picks the next actor runs (actor, target, audit) the way [run-an-actor](../../.agents/skills/run-an-actor/SKILL.md) step 1 does by hand: read `standards/actors.toml`, the committed reports in `*/docs/audits/` and `standards/docs/audits/` and the inbox in `/mnt/project-files/audits/inbox/`, take the pairs longest without a run, prefer product actors while products are under half (as `next-task` does), and skip on-hold projects and targets claimed in the last 24 hours. Then point the skill at it. Why: [decision 0036](../../standards/docs/decisions/0036-audits-for-spare-credits.md).
