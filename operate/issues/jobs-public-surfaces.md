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
