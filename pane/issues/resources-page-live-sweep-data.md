---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Resources inventory / Phase 2: live data in every build"
order: 10
added: 2026-12-07
---

The Resources page shows each resource "Not checked" until pane's build gets the weekly resource sweep's `report.json` (`pane_snapshot --resources FILE`, [the page](../web/src/resources.rs)). Today the sweep (`resources.sh sweep`, in [all-free-tier-usage.yml](../../.github/workflows/all-free-tier-usage.yml)) only uploads it as a workflow artifact. Have the sweep job commit `report.json` to a `resources-results` data branch, the way evals write `evals-results`, and add a `resource-results` task in [pane/web/mise.toml](../web/mise.toml) beside `eval-results` that copies it into `target/` and passes `--resources` in `dev` and `release`, staying grey when the branch is missing. Done when the live pane page shows the sweep's date and live states.
