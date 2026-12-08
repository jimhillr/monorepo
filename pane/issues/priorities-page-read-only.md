---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Work prioritization / Phase 3: pane Priorities page"
order: 30
added: 2026-12-05
---

After work prioritization phase 2, grow pane's Backlog page (open issue files per project, product work first, with weeks of usage) into a read-only Priorities page from `chores priorities --json` in the snapshot. At the top and on Today, a product vs other work split gauge (actual against the `[split]` target, now and last 7 days). Then one table per half, a row per project: status, usage percentage set and actual (now and last 7 days), outstanding work (issues and threads, with roadmap items not yet written as issues), weeks of Claude usage to finish at the set percentage, threads working against the cap, open PRs, next pick and `until`, ending with the half's spikes row, unallocated row and total against its cap. Also planned vs spikes vs interrupts per half this week, the week's spikes and what each produced, and a "Confirm or change priorities" action once `review_by` passes. See section 7 of the [work prioritization plan](../../genai/docs/plans/2026-12-work-prioritization.md).
