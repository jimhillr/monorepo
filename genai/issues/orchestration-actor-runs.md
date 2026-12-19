---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Add agent actor runs to the shared orchestration protocol. The root [AGENTS.md](../../AGENTS.md) says the multi-vendor rules for starting threads live in genai, and [decision 0013](../../standards/docs/decisions/0013-credit-window-scheduler.md) (its actor-run section) and [decision 0036](../../standards/docs/decisions/0036-audits-for-spare-credits.md) make actor runs (`run-an-actor`) the overflow for burst slots PR work can't take: only on a burst (`p < 0.85`), only while the week is behind an even pace (`u7 < e`), at most 4 per check, product actors first, no forge writes. The [credit window prompt](../../standards/docs/scheduled-tasks/credit-window.md) does this today. But [genai/AGENTS.md](../AGENTS.md), Step 3 and Step 5 of [docs/orchestration.md](../docs/orchestration.md) and its Vendor Adapter Matrix ("Coordinator starts project threads with `start-a-new-task`") never mention actors, so an orchestrator following genai alone (an Antigravity one, say) spends every slot on PR work or leaves it empty, and in Conservative mode has no rule at all. Add an actor step to the count decision and a row to the matrix (for Antigravity: whether a blind vendor may run actors, which the both-windows rule suggests it may not). Found by [the docs actor's docs-truth audit](../docs/audits/2026-12-05-docs-docs-truth.md).
