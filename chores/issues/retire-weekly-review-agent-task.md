---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deterministic reviews / Phase 4: retire the agent task"
order: 40
added: 2026-12-15
---

Point the [deep-project-review skill](../../.agents/skills/deep-project-review/SKILL.md) at the project's facts report as its first input (run `chores review-facts` if it is older than a week), make the rotation table in [docs/reviews/README.md](../../docs/reviews/README.md) the log of AI checks and decks, then delete the turned-off Claude scheduled task "Weekly deep project review" and its doc [deep-project-review.md](../../standards/docs/scheduled-tasks/deep-project-review.md) in the same PR. [standards decision 0045](../../standards/docs/decisions/0045-deterministic-project-reviews.md) point 6.
