---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Runway bar / Phase 3: the bar"
order: 30
added: 2026-12-13
---

Add `design_system_dioxus::RunwayBar` and its explainer, the `--ds-health-good`, `-watch`, `-critical` and `-unknown` tokens in every theme and mode (3:1 against the header background, covered by the contrast check), `css/health.css` in `base.css` with a no-JS HTML version for non-Dioxus apps, and a preview sheet page with screenshots of every level in light, dark and accessible mode for Jim's sign-off on the look and the words. The bar turns red on its own when an API answer carries `x-jimhillr-health: critical` or the host's cap error; it stores nothing and requests only `/health.json` on its own origin. Move `Runway` and `FundingBanner` (`dioxus/src/support.rs`) onto `design_system_health` and retire them, keeping the support note. Needs phase 1. [Decision 0004](../docs/decisions/0004-runway-bar-and-graceful-degradation.md) points 3 and 4, [plan](../docs/plans/2026-12-runway-bar-and-degradation.md), DEG-104, DEG-106 and DEG-110 in [the rules](../docs/degradation.md).
