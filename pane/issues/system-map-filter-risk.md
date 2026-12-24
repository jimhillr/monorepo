---
kind: todo
priority: priority
tags: [agent-generated]
epic: "System map / Phase 4: filters"
order: 80
added: 2026-12-23
---

Add the **Risk** filter to the System page ([pane decision 0005](../docs/decisions/0005-system-map.md), "Filters"): which parts are public, which need sign-in, and each part's open risks, read from the project's risk files through the `surface` its `system.toml` names. Pane is behind Access; keep risk scores out of anything pane serves without it. Needs [the first filters](system-map-filters-data-and-privacy.md).
