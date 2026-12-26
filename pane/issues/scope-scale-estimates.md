---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Projects first / Phase 2: narrow what is left"
order: 50
added: 2026-12-26
---

Price **Scale**'s levels for the projects shown ([pane decision 0007](../docs/decisions/0007-projects-first.md), item 8). The estimates are built once for the whole suite in `pane_snapshot`, because products share each vendor's free allowance, so a filter can only narrow the product list today. Keep each service's cost per level in the snapshot (the estimate already has `services`), and show the shown products' part of each level with a line saying the free allowance is shared with the rest. Then delete the `NotNarrowed` note.
