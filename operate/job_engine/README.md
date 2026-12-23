# operate/job_engine

The job engine for deterministic scheduled jobs
([operate decision 0003](../docs/decisions/0003-job-engine.md), amended
2026-12-22): one private Cloudflare Worker, `jimhillr-operate-jobs`, that
native Cron Triggers start. It has no public address and no HTTP routes.

- **Schedule:** `[triggers] crons` in [`wrangler.toml`](wrangler.toml).
  `job_for_cron` in [`src/lib.rs`](src/lib.rs) maps each cron to its job;
  a job whose cron isn't in `wrangler.toml` is built but off.
- **Jobs:** `dependency-audit` (daily 10:30 UTC), `free-tier-usage` (daily
  06:40) and `billing-check` (daily 06:45) are on. `public-surfaces` and
  `retire-resources` are built and off, each with a to-do in
  [operate/issues](../issues/).
- **Reports:** each run writes `reports/<job>.json` to the private R2 bucket
  [`jhr-os-p1-qkefkb4y`](../docs/resources/jhr-os-p1-qkefkb4y.toml). A run
  of the two cost jobs that can't read something still writes its report
  and says why. Pane's Money page shows both.
- **Tokens:** each job has its own, written by Infra Mint
  ([runbook](../docs/runbooks/job-engine-credentials.md)).

The logic is plain Rust that `cargo test` runs; `src/glue.rs` is the only
code that touches the Workers runtime.
