---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Every week now has a real theme, and a placeholder one is left off the plan page ([#1161](https://github.com/jimhillr/monorepo/pull/1161)). What is left: the COOK-008 eval `plans-have-theme-and-staples` (`test_every_plan_file_has_a_theme` in `data_md/tests/integration_test.rs`) only checks that the theme is not empty, so a week that goes back to a placeholder theme would still pass. Make it fail when `WeekPlan::curated_theme()` is `None`. Found by the cookbook actor's live-ux audit: [report](../docs/audits/2026-12-05-cookbook-live-ux.md).
