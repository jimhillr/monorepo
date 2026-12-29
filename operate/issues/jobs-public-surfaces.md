---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 21
added: 2026-12-19
---

Move `all-public-surfaces.yml` (weekly inventory and audit of every public surface) to the private Cloudflare Cron Worker (`operate/job_engine`, [plan](../docs/plans/2026-12-off-github-actions.md)).

**Status (2026-12-22):** `public_surfaces.rs` (#1868) is already ported to pure Rust in `operate/job_engine`, writing `reports/public-surfaces.json` (matching `risk_model::surfaces::LiveAccount` plus `THR-013` checks) to R2 (`jhr-os-p1-qkefkb4y`). **Keys (2026-12-23):** Infra Mint writes this job's own token, `CLOUDFLARE_SURFACES_READ_TOKEN`, straight into the Worker ([runbook](../docs/runbooks/job-engine-credentials.md)). **Remaining:** add `"20 14 * * 1"` to `[triggers] crons`, verify one live run, and delete `all-public-surfaces.yml`.

**Light and Run now** (Jim, 2026-12-29: each check that only has "Run on GitHub" gets Run now; do this one after [jobs-free-tier-usage](jobs-free-tier-usage.md)). In the same PR: a rule for `reports/public-surfaces.json` in `pane_model::job_lights`, the job in the engine's and pane's `STARTABLE` lists, and `job` instead of `by_hand` and the badge on the "Threats: public surfaces" row of `standards/repo-health.toml`. It only reads, so it may have the button ([pane decision 0006](../../pane/docs/decisions/0006-start-checks-from-pane.md)).
