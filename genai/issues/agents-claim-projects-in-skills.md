---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Work prioritization / Phase 2b: agent assignment"
order: 50
added: 2026-12-07
---

Once agents can reach pane's claims API ([pane decision 0002](../../pane/docs/decisions/0002-claims-api.md)), make it routine: the start-a-new-task and run-an-actor skills and [orchestration.md](../docs/orchestration.md) register with chores claims register, claim the project and issue they pick, beat every 10 minutes during long steps, and leave at the end; the coordinator picks with chores next-task --claims instead of --working. Then make --claims the default and read each project's max_threads from genai/priorities.toml when it exists.
