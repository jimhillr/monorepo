---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 22
added: 2026-12-19
---

Move `all-retire-resources.yml` (weekly list and delete of approved temporary resources) to the private Cloudflare Cron Worker (`operate/job_engine`, [plan](../docs/plans/2026-12-off-github-actions.md)).

**Status (2026-12-22):** `retire.rs` (#1871) is already ported to pure Rust in `operate/job_engine` (Cloudflare Pages >14d previews / >30d non-canonical production deployments; branch deletion stays on `all-delete-branches.yml` per PR #1701 so the Worker holds zero GitHub write credentials), writing `reports/retire-resources.json` to R2 (`jhr-os-p1-qkefkb4y`). **Keys (2026-12-23):** Infra Mint writes this job's own token, `CLOUDFLARE_RETIRE_TOKEN` (the only one with Pages Write), straight into the Worker ([runbook](../docs/runbooks/job-engine-credentials.md)). **Remaining:** add `"0 16 * * MON"` to `[triggers] crons` (Cloudflare counts weekdays from 1 = Sunday, so name the day), verify one run, and delete `all-retire-resources.yml`.

**Light, but no Run now** (2026-12-29). Give the "Temporary resources" row of `standards/repo-health.toml` a `job` and its rule in `pane_model::job_lights`, and drop `by_hand` and the badge. This job deletes things for good, so [pane decision 0006](../../pane/docs/decisions/0006-start-checks-from-pane.md) keeps it off the button. A button that only lists what is due would be safe; adding one amends that decision, so ask Jim in that PR.
