# operate/job_engine

Cloudflare Workers job engine for deterministic scheduled jobs ([operate decision 0003](../docs/decisions/0003-job-engine.md)).

- **Scheduler:** one SQLite Durable Object (`Scheduler`) whose alarms drive every `live` job defined in `<project>/jobs/<name>.toml` (zero Cron Triggers used).
- **Routes:**
  - `GET /health` — liveness check (`200 ok`)
  - `GET /version.json` — deployed commit metadata
  - `GET /v1/jobs` — current scheduler state, next run times, and recent run records
  - `POST /v1/jobs/sync` — update registered job definitions and arm the next alarm
  - `POST /v1/jobs/<name>/run` — trigger a single job immediately
- **Dry run:** `DRY_RUN = "1"` in `wrangler.toml` logs what each job would do without performing writes until flipped to `"0"`.
