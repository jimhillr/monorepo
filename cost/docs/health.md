# Health: what feeds each app's runway bar

`cost health` writes one report per product, `health.json`. The product's
own API answers the runway bar from it, at `GET /v1/health` ([design_system decision 0004](../../design_system/docs/decisions/0004-runway-bar-and-graceful-degradation.md),
[DEG rules](../../design_system/docs/degradation.md), format in the
[runway bar plan](../../design_system/docs/plans/2026-12-runway-bar-and-degradation.md#how-the-level-is-made)).
The levels, thresholds and modes come from the `design_system_health`
crate, so the writer and every reader agree.

```bash
# After `cost money` (needs the full git history):
cargo run -p cost_cli -- health --runway target/money/runway.json \
  --usage free-tier-usage.json --billing billing-check.jsonl --out target/health
```

## What goes in

| Input | From | Gives |
| --- | --- | --- |
| `runway.json` (required) | `cost money` ([money.md](money.md#runway)) | The suite's money level, the same for every product. Only money in hand counts: money owed to Jim counts toward `out`, so while he fronts the costs it is `critical`. |
| Usage JSON (optional) | All Free Tier Usage (`free-tiers.sh usage` with `FREE_TIERS_JSON`) | Capacity meters: Workers requests and D1 rows read and written on the busiest of the last 7 days, and D1 storage, each against its free limit. |
| Budget lines (optional) | Billing check (`billing-check.sh` with `BILLING_JSON`) | One meter per vendor amount checked against its budget in [cost/budgets/](../budgets/README.md): `<vendor>_billed_<period>` and `<vendor>_committed_<period>`. |
| [standards/money/health.toml](../../standards/money/health.toml) | Jim, in a PR | Manual levels, each with a reason and an end date. |

A missing usage or budget file leaves those meters out, so capacity reads
`unknown` rather than green. A missing `runway.json` is an error: a bar
without the money signal would hide it.

## How the level and mode are made

- **Meters.** Each meter's share is projected to the end of its window and
  rated `good` under 70%, `watch` from 70% and `critical` from 90% or once
  the cap is hit. Workers requests are held to Workers Paid's 10 million a
  month as a daily average (333,000), since that plan has no daily cap
  ([limits.toml](../../standards/radar/limits.toml)). The busiest full day is already a whole window, and
  vendor amounts are not projected (bills arrive as whole invoices, and a
  committed price already covers the period), so today the projection
  equals the share used.
- **Products.** Every top-level project whose `docs/project.toml` says
  `plane = "product"`, except `retired` ones. All of them share one
  Cloudflare account and the same vendor budgets, so they get the same
  meters until per-product usage is read
  ([to-do](../issues/runway-bar-per-product-meters.md)).
- **`level`** (what the bar shows) is the worst of money, the worst meter
  and any manual level. A manual level can make the bar worse but never
  hides a real problem.
- **`mode`** (what servers do) follows the worst meter, or the manual
  level alone while one is on. It never follows money, so a bar that is
  red only because Jim fronts the costs slows nothing (decision 0004,
  Jim's answer).

## How it reaches each app

No site ships the report as a file (Jim, 2026-12-24: "an API not a json").
Every deploy run makes the reports afresh: the `plan` job of
[mise-projects.yml](../../.github/workflows/mise-projects.yml) runs
`cost money` and `cost health`. A Worker that answers the bar declares
`HEALTH_REPORT = ""` under `[vars]` in its `wrangler.toml`, and its deploy
([cloudflare-worker-assets.toml](../../standards/tasks/cloudflare-worker-assets.toml))
puts the product's report there. `GET /v1/health` answers from it with
`design_system_health`'s `HealthReport::api_body`, which leaves out the
months of runway, the meters' names and shares, and the reason for a manual
level. Blue Eel's API
([src/health.rs](../../sparkhill/blue_eel_manage_worker/src/health.rs)) does
this today.

If the step fails, the deploy goes on, the API answers `unknown` and the
bar is gray. So it is when the report is more than 3 days old, which
happens to a Worker not deployed for 3 days.

These reports have the money level and Jim's manual levels, but no capacity
meters: a deploy run can't read the daily usage. So today the bar never
warns ahead of time that an app is near a free limit; it still turns red the
moment the host refuses a request. The
[daily refresh](../../operate/issues/runway-bar-daily-health.md) fixes both.

## Where it runs

The `health` job of the daily All Free Tier Usage workflow runs
`cost money` and `cost health` after the usage and billing jobs and keeps
`target/health/<product>/health.json` and `runway.json` as the run's
`runway-health` artifact. It moves to the job engine with the rest of that
workflow ([operate to-do](../../operate/issues/jobs-free-tier-usage.md)).
