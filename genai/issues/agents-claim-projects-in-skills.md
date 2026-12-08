---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Work prioritization / Phase 2b: agent assignment"
order: 30
added: 2026-12-07
---

Make claims routine ([genai decision 0003](../docs/decisions/0003-claims-in-the-repo.md)): the start-a-new-task and run-an-actor skills and [orchestration.md](../docs/orchestration.md) run chores claims claim <project> --item <issue> --label <vendor: thread title> --link <thread url> once they pick, chores claims renew hourly during long work, and chores claims release once the PR is open or the work stops; the coordinator picks with chores next-task --claims. Then make --claims the default and read each project's max_threads from genai/priorities.toml when it exists.
