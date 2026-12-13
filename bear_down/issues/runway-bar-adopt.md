---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Runway bar / Phase 7: first adopters"
order: 70
added: 2026-12-13
---

Put `RunwayBar` at the top of Bear Down's header, replacing `FundingBanner { runway: Runway::Unknown }` in `web/src/main.rs`, write `docs/degradation.toml` (live-score polling is `optional`: every 2 minutes instead of 30 seconds in conserve mode, last scores only in shed mode; recommendations `standard`; the money page and sign-in `essential`), and make the live-scores client back off on `Retry-After` and show the shared notice. Before and after screenshots in the PR. Needs runway bar phases 3 and 4. [Decision](../../design_system/docs/decisions/0004-runway-bar-and-graceful-degradation.md), [plan](../../design_system/docs/plans/2026-12-runway-bar-and-degradation.md).
