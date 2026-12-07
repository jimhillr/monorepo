---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Work prioritization / Phase 2b: agent assignment"
order: 25
added: 2026-12-06
---

Jim, 2026-12-06: "I think the prioritization feature also needs an assignment feature so that if multiple agents are working they don't conflict with each other. Agents can register their existence and then assign or unassign themselves from a project." Today the only guard is the coordinator passing `--working` (one project per working thread) and `--skip` to `chores next-task` ([orchestration.md](../docs/orchestration.md)), which lives in one coordinator's head, and the audit inbox's `claimed.txt` files, which only cover audits. Write a genai decision, then build it: agents of any vendor register (vendor, session or thread link, start time) and assign or unassign themselves to a project, and optionally an issue file, through `chores assign` / `chores unassign` / `chores agents`; every assignment is a lease that expires without a heartbeat so a crashed session frees its project; `chores next-task` reads live assignments instead of `--working` and refuses a project at its thread cap (default 2, plan section 3) or an issue already assigned. Decide where the live registry lives (files before databases, but git commits per claim would flood the forges: compare a data branch like `evals-results`, the jimhillr-secrets broker Worker with KV or D1, and a file in the project's shared folder), with cost now, at 5x and at 100x, and keep it in the dev plane. Pane's Backlog page then shows who is assigned to each project ([pane issue](../../pane/issues/backlog-show-assigned-agents.md)). See the [work prioritization plan](../docs/plans/2026-12-work-prioritization.md).
