---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-25
---

Point 5 of [decision 0024](../docs/decisions/0024-rules-first-then-ratings-then-odds.md), after [the picks](rules-first-picks-without-percentages.md). While games are on, lead with what today's scores would settle: the seeding if they hold (there today) and the magic numbers they would leave. Then drop the live odds and the "still at stake" percentages, or move them behind **Why it matters**. The search in `cli/src/clinch/` has to run in the page for this, so first measure its size and time in wasm.
