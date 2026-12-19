---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Runway bar / Phase 7: first adopters"
order: 70
added: 2026-12-13
---

Put `RunwayBar` at the top of Blue Eel's header and write `docs/degradation.toml` (tracing practice works offline and is `essential`; anything that calls a Worker is classified). Blue Eel is analytics-free: add a browser test that the bar requests nothing but `/health.json` on Blue Eel's own origin and stores nothing, and keep the CSP without new hosts. Before and after screenshots in the PR. Needs runway bar phases 3 and 4. [Decision](../../design_system/docs/decisions/0004-runway-bar-and-graceful-degradation.md), [plan](../../design_system/docs/plans/2026-12-runway-bar-and-degradation.md).
