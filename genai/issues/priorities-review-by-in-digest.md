---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Work prioritization / Phase 3: pane Priorities page"
order: 20
added: 2026-12-08
---

When `review_by` in [genai/priorities.toml](../priorities.toml) has passed, the weekly human issues digest should ask Jim to confirm or change his priorities, as the [plan](../docs/plans/2026-12-work-prioritization.md) section 6 says. Today only `chores priorities --check` warns (PRI-002), which nobody reads. Add it to the [human-issues-digest skill](../../.agents/skills/human-issues-digest/SKILL.md), reading the warning from `chores priorities --check`, and show the same action at the top of pane's Priorities page. Phase 1 left it out to keep its PR small.
