---
kind: todo
priority: priority
tags: [agent-generated, agent-ignore]
epic: "Work prioritization / Phase 2: picking by usage percentage"
order: 20
added: 2026-12-05
---

After phase 1, teach `chores next-task` the picking in the [work prioritization plan](../docs/plans/2026-12-work-prioritization.md): read the product and other work split from `genai/priorities.toml` instead of its hard-coded 50% and send each slot to the half further below target; inside it, interrupts first (counted in their half, capped at half a burst, never for incidents), a spike while that half's spikes are under their percentage, then the project furthest below its usage percentage that has a workable issue and is under its thread cap (default 2), with a planning spike for a starved focus project. Each pick's reason names the half and project targets against actuals. Keep the existing flags. Add `kind: spike` and an optional `size` field (`s`, `m`, `l`) to the issue format and its audit, and update [genai/AGENTS.md](../AGENTS.md), [orchestration.md](../docs/orchestration.md), the start-a-new-task skill and standards/docs/issue-management.md.
