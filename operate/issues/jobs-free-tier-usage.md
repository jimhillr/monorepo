---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 20
added: 2026-12-19
---

Move `all-free-tier-usage.yml` (daily usage against free-tier budgets, plus the billing check) to the private Cloudflare Cron Worker (`operate/job_engine`, [plan](../docs/plans/2026-12-off-github-actions.md)).

**Status (2026-12-22):** `free_tiers.rs` (#1843) and `billing.rs` (#1857) are already ported to pure Rust in `operate/job_engine`, writing version-2 usage and version-1 billing JSON to R2 (`jhr-os-p1-qkefkb4y`, `reports/{free-tier-usage,billing-check}.json`). **Keys (2026-12-23):** Infra Mint writes this job's own Cloudflare tokens, `CLOUDFLARE_USAGE_READ_TOKEN` and `CLOUDFLARE_BILLING_READ_TOKEN`, straight into the Worker ([runbook](../docs/runbooks/job-engine-credentials.md)). The billing check's GitHub and PostHog reads are made by a person at those vendors, so decide here whether to drop them or how they reach the Worker without a person typing a secret; until then the report marks them "not checked". **Remaining:** add `"0 7 * * *"` and `"5 7 * * *"` to `[triggers] crons` in `operate/job_engine/wrangler.toml`, wire `pane`'s Money page to read the R2 JSON, verify one live run, and delete `all-free-tier-usage.yml`.

Bring the workflow's `health` job along: run `cost health` after both checks ([cost/docs/health.md](../../cost/docs/health.md)), with the usage JSON and the budget lines the billing check writes as JSON Lines with `BILLING_JSON` (or teach `cost health` to read the version-1 billing JSON instead).
