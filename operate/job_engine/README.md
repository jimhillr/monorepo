# operate/job_engine

The job engine for deterministic scheduled jobs
([operate decision 0003](../docs/decisions/0003-job-engine.md), amended
2026-12-22): one private Cloudflare Worker, `jimhillr-operate-jobs`, that
native Cron Triggers start. It has no public address; its one HTTP route is
reached only over a service binding.

- **Schedule:** `[triggers] crons` in [`wrangler.toml`](wrangler.toml).
  `job_for_cron` in [`src/lib.rs`](src/lib.rs) maps each cron to its job;
  a job whose cron isn't in `wrangler.toml` is built but off.
- **Jobs:** `dependency-audit` (daily 10:30 UTC), `free-tier-usage` (daily
  06:40), `billing-check` (daily 06:45), `retire-resources` (daily 06:50)
  and `public-surfaces` (weekly).
- **Cleanup:** `retire-resources` deletes old Pages deployments for good
  ([rules](../../standards/docs/resources.md#temporary-resources)), at most
  500 a run, never a project's current one. It is the only job that deletes,
  so it has a light on pane and no **Run now**. Retired projects, Workers and
  Containers are [still to move](../issues/jobs-retire-resources.md).
- **Public surfaces:** compares the live account with the code
  ([rules](../../standards/docs/security.md#public-surfaces)), then asks
  each live site whether it answers as its threat model says
  ([rules](../../standards/docs/security.md#live-check)): about 60 requests
  with no credential, as a stranger would make them
  (`global_fetch_strictly_public` in `wrangler.toml`). Its cron
  fires daily at 14:20 UTC, and it runs when its last report is a week old,
  couldn't read everything, or was made from other files or by an older
  version of the job. `build.rs` builds
  the files in, so a change to one redeploys this Worker.
- **By hand:** a bound Worker sends `POST /run/<job>` for a job in
  `STARTABLE` ([`src/run.rs`](src/run.rs)); pane's **Run now** buttons do
  ([pane decision 0006](../../pane/docs/decisions/0006-start-checks-from-pane.md)).
  It answers when the report is written: `200` done, `404` not a job that
  can be started, `429` it ran under a minute ago, `500` no new report. Only
  a job that changes nothing goes on that list.
- **Reports:** each run writes `reports/<job>.json` to the private R2 bucket
  [`jhr-os-p1-qkefkb4y`](../docs/resources/jhr-os-p1-qkefkb4y.toml). A job
  that can't read something still writes its report and says why. Pane's
  Money page shows the two cost jobs, and its Health page has a light for
  each
  ([`job_lights.rs`](../../pane/model/src/job_lights.rs)).
- **Tokens:** each job has its own, written by Infra Mint
  ([runbook](../docs/runbooks/job-engine-credentials.md)).

The logic is plain Rust that `cargo test` runs; `src/glue.rs` is the only
code that touches the Workers runtime.

## Database backups

Built and off until [its to-do](../../reliability/docs/issues/backups-turn-on.md)
is done. `database-backup` ([`src/backup`](src/backup)) copies every live D1
database each night, without the people who asked to be deleted, to a
private, locked bucket. Why, and for how long:
[reliability decision 0004](../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md#amendment-2026-12-24-what-was-built).
How to restore: [disaster recovery, case B](../../reliability/docs/runbooks/disaster-recovery.md#b-d1-data-is-wrong-or-deleted).
Its tests back up and restore every product's real tables.
