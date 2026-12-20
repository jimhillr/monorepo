---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 20
added: 2026-12-19
---

Move `all-free-tier-usage.yml` (daily usage against free-tier budgets, plus the billing check) to the job engine ([plan](../docs/plans/2026-12-off-github-actions.md)). Port `standards/scripts/free-tiers.sh usage` and `billing-check.sh all` to Rust (a `chores` subcommand and a job engine command over the same library), add `standards/jobs/free-tier-usage.toml`, and keep the JSON that pane's Money page reads somewhere pane can fetch it (R2 or a data branch, not an Actions artifact). The billing half is the Rust collector of [vendor-billing-automation-in-pane](../../cost/issues/vendor-billing-automation-in-pane.md); build it once, as a Worker step. Done when one dry run matches the workflow's table and the workflow file is deleted. First move: also prove the watchdog alerts on a missed run.
