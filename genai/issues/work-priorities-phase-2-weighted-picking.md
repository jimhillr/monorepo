---
kind: todo
priority: priority
tags: [agent-generated, agent-ignore]
epic: "Work prioritization / Phase 2: weighted picking"
order: 20
added: 2026-12-05
---

After phase 1, teach `chores next-task` to read the product and other work split from `genai/priorities.toml` instead of its hard-coded 50% (each slot to the half further below target, spikes and interrupts counted in their half), then the weighted picking in the [work prioritization plan](../docs/plans/2026-12-work-prioritization.md): interrupts first (capped at half a burst, never for incidents), a spike while spikes are under the spike share of the week's thread starts, then the project furthest below its target share that has a workable issue and is under its thread cap (default 2), with a planning spike for a starved focus project; each pick's reason names its target and actual share. Keep the existing flags. Add `kind: spike` to the issue format and its audit, and update [genai/AGENTS.md](../AGENTS.md), [orchestration.md](../docs/orchestration.md), the start-a-new-task skill and standards/docs/issue-management.md.
