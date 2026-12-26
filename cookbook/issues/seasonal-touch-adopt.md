---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Seasonal touches / Phase 3: more apps"
order: 31
added: 2026-12-25
---

Put `SeasonalTouch` first in Cookbook's header (`web/src/components/`) behind a `seasonal_touches` per-user flag, off until Jim turns it on, and leave it off the book viewer. Cookbook has no per-user flags yet, so it first needs an `authz/flags.toml` and the shared Flags page ([auth_sdk decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)), after [its access pattern](authz-phase-4-cookbook-grants.md). Before and after screenshots in the PR. [Decision](../../design_system/docs/decisions/0006-seasonal-touches.md).
