---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Runway bar / Phase 2: cost health"
order: 20
added: 2026-12-13
---

Add `cost health`, which writes one `health.json` per product (format in the [plan](../../design_system/docs/plans/2026-12-runway-bar-and-degradation.md#how-the-level-is-made)): the suite's money level from `runway.json`, the product's capacity meters from the All Free Tier Usage and Billing check results projected to the end of each window, and any manual level in `standards/money/health.toml` (Jim only, with a reason and an end date). Count only money in hand (Jim, 2026-12-13): money owed to Jim counts toward `out`. Write both the bar `level` (worse of money and capacity) and the `mode` (capacity or a manual level only), and record in `money.md` that money owed to Jim counts toward `out`. Run it in the daily jobs. [Decision](../../design_system/docs/decisions/0004-runway-bar-and-graceful-degradation.md) points 1, 2 and 9.
