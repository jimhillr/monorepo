---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Backups / Phase 1: nightly copies"
order: 10
added: 2026-12-24
---

Turn on the nightly database backup ([decision 0004](../decisions/0004-backups-in-r2-with-a-key-nobody-holds.md#amendment-2026-12-24-what-was-built)), which is built and tested but off. Until then D1's own Time Travel (30 days) is the only copy.

1. **First, narrow the infra read key.** `cloudflare-infra-read` in `infra/docs/secrets.toml` holds `Workers R2 Storage Read`, but plans need only bucket settings (`infra/src/scopes.rs`, `cloudflare_r2_*`). Cloudflare's API schema names a narrower group, `Workers R2 Storage Metadata Read`, for listing buckets and reading a custom domain, and leaves the lifecycle route's unstated. Confirm the group is offered to our account (Infra Mint stops, listing similar names, when it isn't) and that a plan of the `cloudflare` stack passes with it. If not, have plans leave out the R2 resources (`-exclude`, as `infra/scripts/tofu.sh` does for auth0) and drop the permission. Then check that every other key in that file holds no more R2 or D1 than its job needs.
2. **Declare the token** in `infra/docs/secrets.toml`: `operate-jobs-database-backup`, `level = "job"`, target `worker:jimhillr-operate-jobs`, secret `CLOUDFLARE_BACKUP_READ_TOKEN`, `Account Settings Read` and `D1 Read` only, like the job engine's other four; with its rows in [job-engine-credentials.md](../../../operate/docs/runbooks/job-engine-credentials.md), [secret-rotation.md](../../../standards/docs/secret-rotation.md) and the `job-engine-tokens` check in `standards/settings.toml`. Jim approves the Infra Mint run.
3. **Switch the job on:** add `"10 8 * * *"` to `crons` in `operate/job_engine/wrangler.toml`, count it in `operate/docs/cost.toml`, and take "not on yet" out of the docs.
4. **Check the first night:** `reports/database-backup.json` in R2 `jhr-os-p1-qkefkb4y` is green and lists every live database, `not_backed_up` names nothing that matters, and the bucket `jhr-os-p1-3c432btt` shows both lock rules and both delete rules. Load one copy into a scratch database with the commands in [case B](../runbooks/disaster-recovery.md#b-d1-data-is-wrong-or-deleted), compare its rows with the manifest, and correct the runbook where a command was wrong.

Done when the runbook says when that restore was run.
