---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Projects first / Phase 2: narrow what is left"
order: 40
added: 2026-12-26
---

Make the **System** map follow the filter bar ([pane decision 0007](../docs/decisions/0007-projects-first.md), item 8): one plane chosen opens that plane's level, one project opens the project, and several dim the parts outside them. The map already has levels in its address (`at=dev/pane`, [pane decision 0005](../docs/decisions/0005-system-map.md)); the filter should set the level only when the address names none, so a link to a level still opens it. Then delete the `NotNarrowed` note.
